/* The garbage collector.
 *
 * It finds every object the program can still reach, and makes the memory of all others available
 * again. Objects never move. All threads of the program stand still in the meantime.
 *
 * Stacks and registers hold pointers among other numbers, and nothing tells them apart. So whatever
 * looks like a pointer to an object, or to the inside of one, keeps that object alive. Within
 * objects, the type tells exactly where the references are.
 *
 * The heap is one long range of addresses, reserved at the start and put to use bit by bit. It is
 * divided into blocks of 32 KB. Small objects live in blocks that are cut into cells of one size.
 * Big ones lie next to each other in other blocks, and may reach across several. `heap.block`
 * describes each block. `heap.state` has a byte for every 16 bytes of the heap (a grain), which tells
 * if an object starts there and if it has been reached.
 *
 * After marking, the state of every object that was not reached is reset to 0, and that is all it
 * takes to free it. A thread that needs memory takes a block with free cells and walks through it.
 * It clears about 1 KB at a time, so that the memory is still in the cache when the program uses it,
 * and sets the states. From there `eer_new` can hand out cells just by moving a pointer. */

#ifndef _GNU_SOURCE
#define _GNU_SOURCE
#endif
#include "memory.h"
#include "stack.h"
#include <errno.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <unistd.h>
#ifdef _WIN32
#include "windows.h"
#else
#include <linux/futex.h>
#include <pthread.h>
#include <sched.h>
#include <signal.h>
#include <sys/mman.h>
#include <sys/syscall.h>
#include <time.h>
#include <ucontext.h>
#endif

#define KB ((size_t) 1 << 10)
#define MB ((size_t) 1 << 20)
#define NOINLINE __attribute__((noinline))

/* ----- the operating system ----- */

/* Only this part and the one that stops threads depend on it. For Windows, see windows.h. */

#define HUGE_PAGE (2 * MB)

#ifndef _WIN32

#define STOP_SIGNAL SIGPWR /* rarely used for anything else */

/* Reserves a range of addresses that cannot be used yet. Returns 0 if that would take more than half
 * of the addresses that are left; there may be a limit, and others need some too. */
static uintptr_t os_reserve(size_t size) {
    char *p = mmap(NULL, 2 * size, PROT_NONE, MAP_PRIVATE | MAP_ANONYMOUS | MAP_NORESERVE, -1, 0);
    if (p == MAP_FAILED) return 0;
    munmap(p + size, size);
    return (uintptr_t) p;
}

/* Makes a part of the range usable. It is zero at first. */
static bool os_commit(void *p, size_t size) { return mprotect(p, size, PROT_READ | PROT_WRITE) == 0; }

/* Gives memory back. It stays usable, and is zero when it is used again. */
static void os_release(void *p, size_t size) { madvise(p, size, MADV_DONTNEED); }

static void os_use_huge_pages(void *p, size_t size) { madvise(p, size, MADV_HUGEPAGE); }

/* Sleeps until somebody calls `os_wake`, unless *p has changed already. May return early. */
static void os_wait(_Atomic u32 *p, u32 value) {
    syscall(SYS_futex, p, FUTEX_WAIT_PRIVATE, value, NULL, NULL, 0);
}

static void os_wake(_Atomic u32 *p, int threads) {
    syscall(SYS_futex, p, FUTEX_WAKE_PRIVATE, threads, NULL, NULL, 0);
}

/* Waits a little, and longer after many tries. */
static void os_pause(u32 tries) {
    if (tries > 1000) {
        nanosleep(&(struct timespec) {0, 20000}, NULL);
        return;
    }
#ifdef __x86_64__
    __builtin_ia32_pause();
#else
    __asm__ volatile("yield");
#endif
}

static u64 os_now(void) {
    struct timespec t;
    clock_gettime(CLOCK_MONOTONIC, &t);
    return (u64) t.tv_sec * 1000000000 + (u64) t.tv_nsec;
}

static size_t os_memory(void) { return (size_t) sysconf(_SC_PHYS_PAGES) * (size_t) sysconf(_SC_PAGESIZE); }

/* Where the stack of a thread ended when a signal stopped it. */
static char *os_stack_end(const ucontext_t *context) {
#ifdef __x86_64__
    return (char *) context->uc_mcontext.gregs[REG_RSP] - 128; /* functions may use that much below it */
#else
    return (char *) context->uc_mcontext.sp;
#endif
}

static u32 os_processors(void) {
    cpu_set_t set;
    return sched_getaffinity(0, sizeof set, &set) == 0 ? (u32) CPU_COUNT(&set) : 1;
}

/* A gate is where the collector and its helpers wait for each other, while other threads stand still. */
#define make_gates() ((void) 0)
#define gate_wait(gate, p, value) os_wait(p, value)
#define gate_wake(gate, p, threads) os_wake(p, (int) (threads))

#else

/* Windows stops a thread anywhere, even where it has locked something that `os_wake` needs, too. So a
 * gate is an object of the system, which nobody can lock. */
enum { GATE_STOPPED, GATE_TURN, GATE_INSIDE, GATES };
static HANDLE gates[GATES];

static void make_gates(void) {
    for (int i = 0; i < GATES; i++) gates[i] = CreateSemaphoreW(NULL, 0, LONG_MAX, NULL);
}

static void gate_wait_at(int gate, _Atomic u32 *p, u32 value) {
    if (atomic_load(p) == value) WaitForSingleObject(gates[gate], INFINITE);
}
#define gate_wait(gate, p, value) gate_wait_at(gate, p, value)
#define gate_wake(gate, p, threads) ((threads) ? (void) ReleaseSemaphore(gates[gate], (LONG) (threads), NULL) : (void) 0)

#endif

/* ----- the heap ----- */

#define GRAIN 16
#define BLOCK (32 * KB)
#define CHUNK KB /* how much memory to get ready at a time */
#define COMMIT_STEP (128 * MB / BLOCK)

/* The state of a grain is 0 if no object starts there. After the state of a big object, the next
 * eight bytes contain its size in grains, with four bits in each. */
enum {
    HALF = 8,    /* the object starts in the middle of the grain */
    MARKED = 16, /* it can be reached */
    OBJECT = 32,
    LEAF = 64,   /* it contains no references */
    NEW = 128,   /* instead of OBJECT: a big object that is not ready yet */
};

typedef struct Block {
    enum { FREE, CELLS, BIG } kind : 8;
    u8 class;       /* CELLS: index in cell_size */
    bool leaf;      /* CELLS: for objects without references */
    u16 dirty;      /* only this many grains at the start may contain something other than zeros */
    u16 free;       /* CELLS: total size of the free ones */
    uintptr_t link; /* CELLS: the next block in a list; BIG: the object that reaches into this block
                     * from the one before, or 0 */
} Block;

static struct {
    uintptr_t base;    /* the address of block 0, which is not used, so that 0 can mean none */
    u8 *state;
    Block *block;
    u32 reserved, committed; /* number of blocks */
    u32 end;           /* all blocks from here on are free and have never been used */
    u32 used, max;     /* number of blocks that are not free, and the limit for it */
    u32 usual_max;     /* `max` is a little higher while an OutOfMemoryError is made */
    size_t allocated;  /* bytes handed out since the last collection */
    size_t budget;     /* when it is time for the next one */
    size_t live;       /* bytes left by the last one */
    u32 cells[2][EER_CLASSES]; /* lists of blocks with free cells */
    u32 free;          /* no block before this one is free */
    uintptr_t gap[48]; /* where to look for a gap of about 2^n bytes between big objects */
    _Atomic u32 lock;
} heap;

EerGcStats eer_gc_stats;

/* Every multiple of 8 up to 128, then of 16 up to 256. The rest are chosen so that little of a block
 * is left over, and so that arrays of 2^n bytes fit well with the 17 bytes they need on top. */
static const u16 cell_size[] = {
    0, 0, 16, 24, 32, 40, 48, 56, 64, 72, 80, 88, 96, 104, 112, 120, 128,
    144, 160, 176, 192, 208, 224, 240, 256, 288, 336, 384, 448, 544, 640, 768, 896, 1056,
};
#define CLASSES (sizeof cell_size / sizeof *cell_size)
#define CELL_MAX 1056
_Static_assert(CLASSES <= EER_CLASSES, "eer_bump is too short");

static u8 class_of[CELL_MAX / 8 + 1]; /* the class for a size in units of 8 bytes, rounded up */
static u32 inverse[CLASSES];          /* 2^32 / size, rounded up, to divide by multiplying */

static uintptr_t block_address(u32 b) { return heap.base + b * BLOCK; }
static u32 block_at(uintptr_t p) { return (u32) ((p - heap.base) / BLOCK); }
static u8 *state_of(uintptr_t p) { return &heap.state[(p - heap.base) / GRAIN]; }

static size_t big_size(uintptr_t p) {
    const u8 *state = state_of(p);
    size_t grains = 0;
    for (int i = 8; i > 0; i--) grains = grains << 4 | state[i];
    return grains * GRAIN;
}

static void set_big_size(uintptr_t p, size_t size) {
    u8 *state = state_of(p);
    size_t grains = size / GRAIN;
    for (int i = 1; i <= 8; i++, grains >>= 4) state[i] = grains & 15;
}

/* Returns the first big object that starts at p or later, or `end` if there is none before that. */
static uintptr_t next_big(uintptr_t p, uintptr_t end) {
    u8 *s = state_of(p), *last = state_of(end);
    const u64 starts = (OBJECT | NEW) * (u64) 0x0101010101010101;
    while (s < last && !(*s & (OBJECT | NEW))) {
        u64 next;
        s++;
        while (last - s >= 8 && (memcpy(&next, s, 8), !(next & starts))) s += 8;
    }
    return heap.base + (size_t) (s - heap.state) * GRAIN;
}

/* A thread that waits for this is stopped like any other, but one that has it is not. */
static void lock(_Atomic u32 *l) {
    /* 1: locked, 2: and somebody may be sleeping */
    for (u32 tries = 0; tries < 100; tries++) {
        u32 state = 0;
        if (atomic_compare_exchange_weak(l, &state, 1)) return;
        os_pause(tries);
    }
    while (atomic_exchange(l, 2) != 0) os_wait(l, 2);
}

static void unlock(_Atomic u32 *l) {
    if (atomic_exchange(l, 0) == 2) os_wake(l, 1);
}

/* The same for the time while other threads stand still. For the reason above `gates`, this must not
 * use `os_wait` and `os_wake` on Windows. These locks are only held for a moment, so trying is enough. */
#ifdef _WIN32
static void lock_inside(_Atomic u32 *l) {
    for (u32 tries = 0; atomic_exchange(l, 1) != 0; tries++) os_pause(tries);
}
static void unlock_inside(_Atomic u32 *l) { atomic_store(l, 0); }
#else
#define lock_inside lock
#define unlock_inside unlock
#endif

/* ----- checks ----- */

/* With -DEER_GC_DEBUG, free memory is filled with a pattern, and the collector checks its own work.
 * If AddressSanitizer is in use too, it reports every access to a freed object. */
#ifdef EER_GC_DEBUG
#define CHECK(x) ((x) ? (void) 0 : check_failed(#x, __LINE__))
#define FREED 0xF5EEDF5EEDF5EED0

static EER_NORETURN void check_failed(const char *what, int line) {
    char text[200];
    int n = snprintf(text, sizeof text, "memory.c:%d: check failed: %s\n", line, what);
    if (write(2, text, (size_t) n)) {}
    abort();
}

#ifdef __SANITIZE_ADDRESS__
#include <sanitizer/asan_interface.h>
#else
#define ASAN_POISON_MEMORY_REGION(p, size) ((void) 0)
#define ASAN_UNPOISON_MEMORY_REGION(p, size) ((void) 0)
#endif

static void memory_freed(uintptr_t p, size_t size) {
    for (size_t i = 0; i < size / 8; i++) ((u64 *) p)[i] = FREED;
    ASAN_POISON_MEMORY_REGION((void *) p, size);
}

/* Nobody may have written to it since it was freed. */
static void memory_taken(uintptr_t p, size_t size) {
    ASAN_UNPOISON_MEMORY_REGION((void *) p, size);
    for (size_t i = 0; i < size / 8; i++) CHECK(((u64 *) p)[i] == FREED || ((u64 *) p)[i] == 0);
}
#else
#define CHECK(x) ((void) 0)
#define ASAN_UNPOISON_MEMORY_REGION(p, size) ((void) 0)
static inline void memory_freed(uintptr_t p, size_t size) { (void) p, (void) size; }
static inline void memory_taken(uintptr_t p, size_t size) { (void) p, (void) size; }
#endif

/* ----- threads ----- */

typedef struct Range {
    void *start, *end;
} Range;

/* The part of a block that a thread has yet to walk through. */
typedef struct Cursor {
    uintptr_t next, end;
    bool dirty;
} Cursor;

#define THREAD_ROOTS 8

typedef struct Thread {
    struct Thread *next, **link; /* `link` is NULL unless the thread is registered */
#ifdef _WIN32
    HANDLE handle;
    bool is_suspended;
    CONTEXT *context; /* its registers */
    char *registers_start, *registers_end;
#else
    pid_t id;
#endif
    void *stack_top;
    /* These are set while the thread stands still. */
    void *stack_end;
    Range registers; /* where they are, if not on the stack */
    EerBump (*bump)[EER_CLASSES];
    Cursor cursor[2][EER_CLASSES];
    Range roots[THREAD_ROOTS];
    u32 root_count;
    volatile bool busy, stop_later;
} Thread;

__thread EerBump eer_bump[2][EER_CLASSES];
static __thread Thread self EER_TLS;
static Thread *threads; /* changes only while the heap is locked */
static u32 thread_count;

/* While `turn` is odd, all threads except the collecting one stand still. `stopped` counts them. */
static _Atomic u32 turn, stopped;

static void stand_still(void *stack_end, Range registers) {
    u32 now = atomic_load(&turn);
    if (now % 2 == 0 || !self.link) return; /* the signal came from somewhere else */
    self.stack_end = stack_end;
    self.registers = registers;
    if (atomic_fetch_add(&stopped, 1) + 2 == thread_count) gate_wake(GATE_STOPPED, &stopped, 1);
    while (atomic_load(&turn) == now) os_wait(&turn, now);
}

#ifndef _WIN32

/* This runs on a stack of its own if the thread has one for signals (`sigaltstack`), because its usual
 * stack may be full. The system has just put all registers there, above the frame of this function,
 * and nothing else. Otherwise they are on the usual stack, below the end that it had. */
static void on_stop_signal(int signal, siginfo_t *info, void *context) {
    (void) signal, (void) info;
    int e = errno;
    if (self.busy) self.stop_later = true;
    else {
        char *stack_end = os_stack_end(context), *here = __builtin_frame_address(0);
        const stack_t *own = &((ucontext_t *) context)->uc_stack;
        char *start = own->ss_sp;
        bool elsewhere = (uintptr_t) here - (uintptr_t) start < own->ss_size;
        stand_still(stack_end, (Range) {here, elsewhere ? start + own->ss_size : stack_end});
    }
    errno = e;
}

static bool stop_thread(Thread *t) { return syscall(SYS_tgkill, getpid(), t->id, STOP_SIGNAL), false; }
static void continue_thread(Thread *t) { (void) t; }

#else

#define CONTEXT_PARTS (CONTEXT_CONTROL | CONTEXT_INTEGER | CONTEXT_FLOATING_POINT | CONTEXT_XSTATE)
#define VECTOR_PARTS 0xE4 /* the parts of vector registers that a CONTEXT itself has no room for */

/* While references are copied, some can be in vector registers and nowhere else. */
static void make_registers(Thread *t) {
    DWORD size = 0;
    InitializeContext(NULL, CONTEXT_PARTS, NULL, &size);
    if (size < sizeof(CONTEXT) + 16) size = sizeof(CONTEXT) + 16;
    t->registers_start = calloc(1, size);
    if (!t->registers_start) abort();
    t->registers_end = t->registers_start + size;
    if (InitializeContext(t->registers_start, CONTEXT_PARTS, &t->context, &size)) SetXStateFeaturesMask(t->context, VECTOR_PARTS);
    else {
        t->context = (CONTEXT *) (((uintptr_t) t->registers_start + 15) & ~(uintptr_t) 15);
        t->context->ContextFlags = CONTEXT_CONTROL | CONTEXT_INTEGER | CONTEXT_FLOATING_POINT;
    }
}

/* Returns whether the thread stands still already. If it is busy, it will do so on its own. */
static bool stop_thread(Thread *t) {
    SuspendThread(t->handle);
    if (!GetThreadContext(t->handle, t->context)) abort(); /* before this returns, the thread may still run */
    t->is_suspended = !t->busy;
    if (t->is_suspended) {
        t->stack_end = (void *) t->context->Rsp;
        t->registers = (Range) {t->registers_start, t->registers_end};
        return true;
    }
    t->stop_later = true;
    ResumeThread(t->handle);
    return false;
}

static void continue_thread(Thread *t) {
    if (t->is_suspended) ResumeThread(t->handle);
    t->is_suspended = false;
}

#endif

/* Calls a function that uses its `__builtin_frame_address(0)` as the end of the stack. All registers
 * that may still matter to the callers are on the stack above it by then. */
static NOINLINE void with_registers_saved(void (*f)(void)) {
    __builtin_unwind_init();
    f();
    __asm__ volatile(""); /* otherwise the registers might be restored first, and the call become a jump */
}

static NOINLINE void stand_still_here(void) { stand_still(__builtin_frame_address(0), (Range) {NULL, NULL}); }

/* If yet another signal arrives while the thread stands still, it must not be counted twice. */
static EER_COLD void stop_now(void) {
    do {
        self.busy = true;
        self.stop_later = false;
        with_registers_saved(stand_still_here);
        self.busy = false;
    } while (self.stop_later);
}

/* Between these two the thread cannot be stopped, so it must not wait for anything. */
static void begin_busy(void) {
    self.busy = true;
    atomic_signal_fence(memory_order_seq_cst);
}

static void end_busy(void) {
    atomic_signal_fence(memory_order_seq_cst);
    self.busy = false;
    atomic_signal_fence(memory_order_seq_cst);
    if (EER_UNLIKELY(self.stop_later)) stop_now();
}

/* The heap must be locked. That way, no thread is stopped while it is changing the heap. */
static void stop_world(void) {
    begin_busy();
    atomic_store(&stopped, 0);
    atomic_fetch_add(&turn, 1);
    for (Thread *t = threads; t; t = t->next)
        if (t != &self && stop_thread(t)) atomic_fetch_add(&stopped, 1);
    for (u32 n; (n = atomic_load(&stopped)) + 1 < thread_count;) gate_wait(GATE_STOPPED, &stopped, n);
}

static void start_world(void) {
    atomic_fetch_add(&turn, 1);
    for (Thread *t = threads; t; t = t->next) continue_thread(t);
    os_wake(&turn, INT32_MAX);
    end_busy();
}

void eer_gc_register_thread(void *stack_top) {
    eer_stack_probe();
#ifdef _WIN32
    HANDLE process = GetCurrentProcess();
    if (!DuplicateHandle(process, GetCurrentThread(), process, &self.handle, 0, FALSE, DUPLICATE_SAME_ACCESS)) abort();
    make_registers(&self);
#else
    sigset_t set;
    sigemptyset(&set);
    sigaddset(&set, STOP_SIGNAL);
    pthread_sigmask(SIG_UNBLOCK, &set, NULL);
    self.id = (pid_t) syscall(SYS_gettid);
#endif
    self.stack_top = stack_top;
    self.bump = eer_bump;
    lock(&heap.lock);
    self.next = threads;
    self.link = &threads;
    if (threads) threads->link = &self.next;
    threads = &self;
    thread_count++;
    unlock(&heap.lock);
}

void eer_gc_unregister_thread(void) {
    eer_stack_probe();
    lock(&heap.lock);
    *self.link = self.next;
    if (self.next) self.next->link = self.link;
    thread_count--;
    unlock(&heap.lock);
#ifdef _WIN32
    CloseHandle(self.handle);
    free(self.registers_start);
#endif
    memset(&self, 0, sizeof self);
    memset(eer_bump, 0, sizeof eer_bump);
}

/* ----- helpers ----- */

/* Larger collections are shared with other processors. These threads do nothing else, never touch
 * the program's data, and are only created once there has been such a collection. */
#define MAX_WORKERS 8
#define OPEN ((u32) 1 << 31)

static struct {
    u32 count;
    void (*task)(u32 worker);
    _Atomic u32 turn;   /* changes when there is something to do */
    _Atomic u32 inside; /* how many helpers are at work, plus OPEN while others may join them */
} helpers;

#ifdef _WIN32
static DWORD WINAPI help(void *worker) {
#else
static void *help(void *worker) {
#endif
    for (u32 turn = 0;;) {
        u32 now = atomic_load(&helpers.turn), n = atomic_load(&helpers.inside);
        if (now == turn) {
            gate_wait(GATE_TURN, &helpers.turn, turn);
            continue;
        }
        turn = now;
        while ((n & OPEN) && !atomic_compare_exchange_weak(&helpers.inside, &n, n + 1)) {}
        if (!(n & OPEN)) continue; /* too late */
        helpers.task((u32) (uintptr_t) worker);
        if (atomic_fetch_sub(&helpers.inside, 1) == 1) gate_wake(GATE_INSIDE, &helpers.inside, 1);
    }
    return 0;
}

/* Works on something, along with all helpers that show up before it is done. */
static void run_together(void (*task)(u32 worker)) {
    helpers.task = task;
    atomic_store(&helpers.inside, OPEN);
    atomic_fetch_add(&helpers.turn, 1);
    gate_wake(GATE_TURN, &helpers.turn, helpers.count);
    task(0);
    atomic_fetch_and(&helpers.inside, ~OPEN);
    for (u32 n; (n = atomic_load(&helpers.inside)) > 0;) gate_wait(GATE_INSIDE, &helpers.inside, n);
}

/* ----- marking ----- */

/* Reads words of any type, whatever the compiler believes to be there. */
typedef uintptr_t __attribute__((may_alias)) Word;

#ifndef MARK_STACK /* tests make it smaller */
#define MARK_STACK (256 * MB) /* only takes memory where it is used */
#endif
#define QUEUE 32
#define SLICE (16 * KB)       /* larger objects are read in parts of this size */

/* A stack of references that still have to be followed. If the lowest bit is set, it is not a
 * reference: the object around this address has to be read from here on. */
typedef struct Marker {
    uintptr_t *stack, *limit, *bottom, *top;
} Marker;

static Marker marker[MAX_WORKERS];
static _Atomic bool overflow; /* a stack was full, and references were dropped */

/* Work that markers have given away because others had none. */
static struct {
    _Atomic u32 lock, count;
    _Atomic u32 markers, idle; /* `idle` of the markers are waiting for work, or have gone home */
    uintptr_t entry[4096];
} shared;

static void share_work(Marker *m) {
    if (atomic_load(&shared.count) > 0) return;
    lock_inside(&shared.lock);
    if (shared.count == 0) { /* still */
        size_t n = (size_t) (m->top - m->bottom) / 2, max = sizeof shared.entry / sizeof *shared.entry;
        if (n > max) n = max;
        /* What is at the bottom usually leads to more than what is at the top. */
        memcpy(shared.entry, m->bottom, n * sizeof *shared.entry);
        m->bottom += n;
        shared.count = (u32) n;
    }
    unlock_inside(&shared.lock);
}

/* Waits until there is something to do. Returns false if nobody has any work left. */
static bool get_work(Marker *m) {
    m->top = m->bottom = m->stack;
    atomic_fetch_add(&shared.idle, 1);
    for (u32 tries = 0;; tries++) {
        if (atomic_load(&shared.count) > 0) {
            lock_inside(&shared.lock);
            u32 count = shared.count, idle = shared.idle, n = (count + idle - 1) / idle;
            memcpy(m->top, &shared.entry[count - n], n * sizeof *shared.entry);
            m->top += n;
            shared.count = count - n;
            if (n > 0) shared.idle--;
            unlock_inside(&shared.lock);
            if (n > 0) return true;
        }
        if (atomic_load(&shared.idle) == atomic_load(&shared.markers) && atomic_load(&shared.count) == 0) return false;
        os_pause(tries);
    }
}

static bool has_room(Marker *m, uintptr_t *top, size_t n) {
    if (EER_LIKELY((size_t) (m->limit - top) >= n)) return true;
    overflow = true;
    return false;
}

/* Pushes a reference unless it leads out of the heap, like null and constants do. That is hard to
 * predict, so there is no branch. */
static inline uintptr_t *push(uintptr_t *top, uintptr_t p, uintptr_t base, uintptr_t size) {
    *top = p;
    return top + (p - base < size);
}

/* If this may be a pointer to an object or into one, returns the start of the object, otherwise 0. */
static uintptr_t object_around(uintptr_t p) {
    if (p - heap.base >= heap.end * BLOCK) return 0;
    u32 b = block_at(p);
    Block *block = &heap.block[b];
    uintptr_t start = block_address(b), end = start + BLOCK;
    if (block->kind == CELLS) {
        u32 size = cell_size[block->class];
        u32 cell = (u32) (((p - start) * inverse[block->class]) >> 32);
        start += cell * size;
        return start + size <= end && *state_of(start) & OBJECT ? start : 0;
    }
    if (block->kind == BIG) {
        if (block->link) start = block->link;
        while ((start = next_big(start, end)) <= p) {
            uintptr_t next = start + big_size(start);
            if (p < next) return *state_of(start) & OBJECT ? start : 0;
            start = next;
        }
    }
    return 0;
}

/* Pushes everything in a range of memory that may be a pointer. */
__attribute__((no_sanitize("address")))
static uintptr_t *push_words(Marker *m, uintptr_t *top, uintptr_t from, uintptr_t to) {
    for (; from + sizeof(Word) <= to; from += sizeof(Word)) {
        uintptr_t p = object_around(*(Word *) from);
        if (p && has_room(m, top, 1)) *top++ = p;
    }
    return top;
}

/* Pushes the references in the elements between two addresses. */
static uintptr_t *push_elements(Marker *m, uintptr_t *top, const EerType *type, uintptr_t from, uintptr_t to) {
    uintptr_t base = heap.base, size = heap.end * BLOCK;
    if (!has_room(m, top, (to - from) / sizeof(Word))) return top;
    if (type->kind == EER_KIND_REF_ARRAY) {
        for (; from < to; from += sizeof(Word)) top = push(top, *(Word *) from, base, size);
    } else if (type->kind == EER_KIND_STRUCT_ARRAY) {
        for (; from < to; from += type->elem_size)
            for (u32 i = 0; i < type->ref_count; i++) top = push(top, *(Word *) (from + type->refs[i]), base, size);
    }
    return top;
}

/* Pushes the references in anything but a simple object, from some address on. If much is left, the
 * rest has to wait, and may then be read by another marker. So the stack always has room for a part. */
static NOINLINE uintptr_t *push_part(Marker *m, uintptr_t *top, uintptr_t p, uintptr_t from) {
    const EerType *type = *(const EerType **) p;
    /* If there is no type yet, the thread was stopped just before it could store it. */
    bool any_word = !type || type->kind == EER_KIND_CONSERVATIVE;
    size_t step = any_word ? sizeof(Word) : type->elem_size;
    Block *block = &heap.block[block_at(p)];
    uintptr_t end = !any_word ? p + sizeof(EerArray) + (size_t) ((EerArray *) p)->length * step
        : p + (block->kind == CELLS ? cell_size[block->class] : big_size(p));
    if (from == p && !any_word) from += sizeof(EerArray);
    if (EER_UNLIKELY(end - from > SLICE)) {
        uintptr_t next = from + (SLICE / step + 1) * step;
        if (next < end) {
            if (has_room(m, top, 1)) *top++ = next | 1;
            end = next;
        }
    }
    return any_word ? push_words(m, top, from, end) : push_elements(m, top, type, from, end);
}

/* Pushes all references in an object. */
static inline uintptr_t *push_references(Marker *m, uintptr_t *top, uintptr_t p, uintptr_t base, uintptr_t size) {
    const EerType *type = *(const EerType **) p;
    if (EER_UNLIKELY(!type || type->kind != EER_KIND_OBJECT)) return push_part(m, top, p, p);
    u32 n = type->ref_count;
    const u32 *refs = type->refs;
    if (!has_room(m, top, n)) return top;
    for (u32 i = 0; i < n; i++) top = push(top, *(Word *) (p + refs[i]), base, size);
    return top;
}

/* Follows references until there are none left: on this stack or, with `together`, on any. */
static void mark(Marker *m, bool together) {
    /* Memory is slow. So references wait here while the object and its state are on their way to
     * the cache. */
    uintptr_t queue[QUEUE];
    u32 first = 0, waiting = 0;
    uintptr_t *top = m->top, *bottom = m->bottom;
    const uintptr_t base = heap.base, size = heap.end * BLOCK;
    u8 *states = heap.state;
    for (;;) {
        while (waiting < QUEUE && top != bottom) {
            uintptr_t p = *--top;
            __builtin_prefetch((void *) p);
            __builtin_prefetch(&states[(p - base) / GRAIN]);
            queue[(first + waiting++) % QUEUE] = p;
        }
        if (waiting == 0) {
            if (!together || !get_work(m)) break;
            top = m->top;
            bottom = m->bottom;
            continue;
        }
        if (EER_UNLIKELY(together && atomic_load_explicit(&shared.idle, memory_order_relaxed)) && top - bottom > 1) {
            m->top = top;
            share_work(m);
            bottom = m->bottom;
        }
        uintptr_t p = queue[first];
        first = (first + 1) % QUEUE;
        waiting--;

        /* Is this the start of an object that has not been marked? If two markers find it at the same
         * time, both will read it, which does no harm. */
        u8 *state = &states[(p - base) / GRAIN], s = __atomic_load_n(state, __ATOMIC_RELAXED);
        if (((s & ~LEAF) ^ (p % GRAIN)) != OBJECT) {
            if (p & 1) top = push_part(m, top, object_around(p), p - 1);
            continue;
        }
        __atomic_store_n(state, s | MARKED, __ATOMIC_RELAXED);
        if (!(s & LEAF)) top = push_references(m, top, p, base, size);
    }
    m->top = m->bottom = m->stack;
}

/* Pushes everything in a range of memory that may be a pointer, however large it is. */
static void push_roots(Marker *m, void *start, void *end) {
    uintptr_t from = ((uintptr_t) start + sizeof(Word) - 1) & -sizeof(Word), to = (uintptr_t) end;
    while (from < to) {
        uintptr_t stop = to - from > SLICE ? from + SLICE : to;
        if ((size_t) (m->limit - m->top) < SLICE / sizeof(Word)) mark(m, false);
        m->top = push_words(m, m->top, from, stop);
        from = stop;
    }
}

#define MAX_ROOTS 256
static Range roots[MAX_ROOTS]; /* global variables, and the like */
static u32 root_count;

static void mark_task(u32 worker) {
    Marker *m = &marker[worker];
    atomic_fetch_add(&shared.markers, 1);
    if (worker == 0) {
        for (u32 i = 0; i < root_count; i++) push_roots(m, roots[i].start, roots[i].end);
        for (Thread *t = threads; t; t = t->next) {
            push_roots(m, t->stack_end, t->stack_top);
            push_roots(m, t->registers.start, t->registers.end);
            for (u32 i = 0; i < t->root_count; i++) push_roots(m, t->roots[i].start, t->roots[i].end);
        }
    }
    mark(m, true);
}

/* Marks the cells that threads have set aside but not handed out. The threads will go on to use
 * them, and may even be in the middle of doing so. */
static void keep_unused_cells(void) {
    for (Thread *t = threads; t; t = t->next) {
        for (u32 leaf = 0; leaf < 2; leaf++) {
            for (u32 class = 2; class < CLASSES; class++) {
                EerBump bump = t->bump[leaf][class];
                for (uintptr_t p = bump.next; p < bump.limit; p += cell_size[class]) *state_of(p) |= MARKED;
            }
        }
        memset(t->cursor, 0, sizeof t->cursor);
    }
}

/* Calls a function for every marked object, with the references in it on the stack. */
static void visit_marked(void (*visit)(Marker *)) {
    Marker *m = &marker[0];
    for (size_t i = 0; i < heap.end * (BLOCK / GRAIN); i++) {
        u8 state = heap.state[i];
        if ((state & (MARKED | LEAF)) != MARKED) continue;
        m->top = push_references(m, m->top, heap.base + i * GRAIN + (state & HALF), heap.base, heap.end * BLOCK);
        visit(m);
    }
}

static void mark_rest(Marker *m) { mark(m, false); }

/* Finds the references that were dropped, by reading all marked objects again. */
static void mark_after_overflow(void) {
    overflow = false;
    visit_marked(mark_rest);
}

#ifdef EER_GC_DEBUG
static void check_marked(Marker *m) {
    while (m->top != m->stack) {
        uintptr_t p = *--m->top;
        if (p & 1) m->top = push_part(m, m->top, object_around(p), p - 1);
        else CHECK((*state_of(p) & (MARKED | OBJECT)) == (MARKED | OBJECT));
    }
}
#endif

/* ----- sweeping ----- */

/* Frees the cells of a block that were not marked, and unmarks the others. Returns their number. */
static u32 sweep_states(u8 *state) {
    const u64 ones = 0x0101010101010101;
    u64 *words = (u64 *) state;
    u32 count = 0;
    for (u32 i = 0; i < BLOCK / GRAIN / 8; i += 32) {
        u64 sum = 0; /* eight counters of one byte */
        for (u32 j = i; j < i + 32; j++) {
            u64 marked = words[j] / MARKED & ones;
            sum += marked;
            words[j] &= ((marked << 8) - marked) & ~(MARKED * ones);
        }
        /* 256 would not fit into the byte that holds the total. */
        count += sum == 32 * ones ? 256 : (u32) ((sum * ones) >> 56);
    }
    return count;
}

static void sweep_cells(u32 b) {
    Block *block = &heap.block[b];
    u32 size = cell_size[block->class];
    uintptr_t start = block_address(b);
#ifdef EER_GC_DEBUG
    for (uintptr_t p = start; p + size <= start + BLOCK; p += size)
        if ((*state_of(p) & (OBJECT | MARKED)) == OBJECT) memory_freed(p, size);
#endif
    block->free = (u16) ((BLOCK / size - sweep_states(state_of(start))) * size);
}

/* Frees the big objects that were not marked, and the blocks where none are left. */
static void sweep_big(void) {
    uintptr_t p = 0, live_end = 0; /* where the last object ends, and the last one that is alive */
    for (u32 b = 1; b < heap.end; b++) {
        Block *block = &heap.block[b];
        if (block->kind != BIG) continue;
        uintptr_t start = block_address(b), end = start + BLOCK;
        if (live_end <= start) block->link = 0;
        if (p < start) p = start;
        while (p < end && (p = next_big(p, end)) < end) {
            u8 *state = state_of(p);
            size_t size = big_size(p);
            if (*state & (MARKED | NEW)) {
                *state &= (u8) ~MARKED;
                heap.live += size;
                live_end = p + size;
            } else {
                memset(state, 0, 9);
                memory_freed(p, size);
            }
            p += size;
        }
        if (live_end <= start) {
            block->kind = FREE;
            heap.used--;
        }
    }
}

static _Atomic u32 next_sweep;

static void sweep_task(u32 worker) {
    if (worker == 0) sweep_big();
    const u32 step = 64;
    for (u32 b; (b = atomic_fetch_add(&next_sweep, step)) < heap.end;) {
        for (u32 end = b + step < heap.end ? b + step : heap.end; b < end; b++)
            if (heap.block[b].kind == CELLS) sweep_cells(b);
    }
}

/* Makes lists of the blocks with free cells. Returns how many blocks are free but take up memory. */
static u32 list_blocks(void) {
    u32 idle = 0;
    memset(heap.cells, 0, sizeof heap.cells);
    /* Backwards, so that the lists start with the lowest address. */
    for (u32 b = heap.end; --b > 0;) {
        Block *block = &heap.block[b];
        if (block->kind == CELLS) {
            size_t size = cell_size[block->class], all = BLOCK / size * size;
            heap.live += all - block->free;
            if (block->free == all) {
                block->kind = FREE;
                heap.used--;
            } else if (block->free >= BLOCK / 8) { /* less is not worth the walk */
                u32 *list = &heap.cells[block->leaf][block->class];
                block->link = *list;
                *list = b;
            }
        }
        if (block->kind == FREE && block->dirty) idle++;
    }
    while (heap.end > 1 && heap.block[heap.end - 1].kind == FREE && !heap.block[heap.end - 1].dirty) heap.end--;
    heap.free = 1;
    for (u32 i = 0; i < sizeof heap.gap / sizeof *heap.gap; i++) heap.gap[i] = block_address(1);
    return idle;
}

/* ----- collections ----- */

#define MIN_BUDGET (4 * MB)
#define MAX_FLOOR (64 * MB)
#define SHARE_FROM (4 * MB) /* use helpers if about this much is alive */

static bool log_collections;
static u32 max_workers;
static size_t floor_budget = MIN_BUDGET;
static u64 last_end;

/* Gives memory back to the system if there is much more of it than the program will need until the
 * next collection. Only half of the excess goes, since the program may be about to grow again. */
static void release_memory(u32 idle) {
    const u32 group = HUGE_PAGE / BLOCK; /* a huge page must not be broken up */
    size_t needed = heap.budget / BLOCK * 5 / 4 + group;
    size_t excess = idle > needed ? (idle - needed) / 2 : 0;
    for (u32 b = (heap.end - 1) / group * group; b > 0 && excess >= group; b -= group) {
        u32 dirty = 0, i = 0;
        for (; i < group && heap.block[b + i].kind == FREE; i++) dirty += heap.block[b + i].dirty > 0;
        if (i < group || dirty == 0) continue;
        ASAN_UNPOISON_MEMORY_REGION((void *) block_address(b), HUGE_PAGE);
        os_release((void *) block_address(b), HUGE_PAGE);
        for (i = 0; i < group; i++) heap.block[b + i].dirty = 0;
        excess -= group;
    }
    for (u32 i = 0; i <= helpers.count; i++) {
        uintptr_t *rest = marker[i].stack + MB / sizeof(Word);
        if (rest < marker[i].limit) os_release(rest, (size_t) (marker[i].limit - rest) * sizeof(Word));
    }
}

static bool new_marker(Marker *m) {
    size_t size = MARK_STACK;
    uintptr_t p;
    while (!(p = os_reserve(size)) || !os_commit((void *) p, size)) {
        size /= 2;
        if (size < 64 * KB) return false;
    }
    m->stack = m->bottom = m->top = (uintptr_t *) p;
    m->limit = m->stack + size / sizeof(Word);
    return true;
}

#ifdef _WIN32
static bool start_helper(u32 number) {
    HANDLE t = CreateThread(NULL, 0, help, (void *) (uintptr_t) number, 0, NULL);
    return t && CloseHandle(t);
}
#else
static bool start_helper(u32 number) {
    sigset_t all, old;
    sigfillset(&all);
    pthread_sigmask(SIG_SETMASK, &all, &old);
    pthread_t t;
    bool is_started = pthread_create(&t, NULL, help, (void *) (uintptr_t) number) == 0;
    if (is_started) pthread_detach(t);
    pthread_sigmask(SIG_SETMASK, &old, NULL);
    return is_started;
}
#endif

static void start_helpers(void) {
    while (helpers.count + 1 < max_workers) {
        if (!new_marker(&marker[helpers.count + 1]) || !start_helper(helpers.count + 1)) break;
        helpers.count++;
    }
    max_workers = helpers.count + 1;
}

static NOINLINE void collect_now(void) {
    CHECK(self.link);
    self.stack_end = __builtin_frame_address(0);
    self.registers = (Range) {NULL, NULL};
    u64 start = os_now();
    stop_world();
    u64 all_stopped = os_now();

    bool together = helpers.count > 0 && heap.live > SHARE_FROM;
    shared.markers = shared.idle = 0;
    keep_unused_cells();
    if (together) run_together(mark_task);
    else mark_task(0);
    while (overflow) mark_after_overflow();
#ifdef EER_GC_DEBUG
    visit_marked(check_marked);
#endif
    u64 all_marked = os_now();

    heap.live = 0;
    next_sweep = 1;
    if (together) run_together(sweep_task);
    else sweep_task(0);
    u32 idle = list_blocks();
    start_world();
    u64 end = os_now(), pause = end - start;

    /* The more is alive, the longer a collection takes, so the more the program may allocate before
     * the next one. There is a floor, which rises if collections take more than about 5% of the time.
     * Once half of the memory is in use, it is time to be more careful. */
    if (pause * 20 > end - last_end && floor_budget < MAX_FLOOR) floor_budget *= 2;
    last_end = end;
    heap.max = heap.usual_max;
    size_t half = heap.max / 2 * BLOCK, careful = half > heap.live ? half - heap.live : 0;
    size_t budget = 2 * heap.live, allocated = heap.allocated;
    if (careful < heap.live / 4) careful = heap.live / 4;
    if (budget > careful) budget = careful;
    heap.budget = budget > floor_budget ? budget : floor_budget;
    heap.allocated = 0;
    release_memory(idle);
    if (heap.live > SHARE_FROM && helpers.count + 1 < max_workers) start_helpers();

    EerGcStats *s = &eer_gc_stats;
    s->heap_bytes = heap.used * BLOCK;
    s->live_bytes = heap.live;
    s->collections++;
    s->pause_ns += pause;
    if (pause > s->max_pause_ns) s->max_pause_ns = pause;
    if (log_collections) {
        char line[200];
        int n = snprintf(line, sizeof line, "gc %llu: %.1f MB allocated, %.1f MB live, heap %.1f MB, %.3f ms (stop %.3f, mark %.3f, sweep %.3f)\n",
            (unsigned long long) s->collections, (double) allocated / MB, (double) heap.live / MB, (double) s->heap_bytes / MB, (double) pause / 1e6,
            (double) (all_stopped - start) / 1e6, (double) (all_marked - all_stopped) / 1e6, (double) (end - all_marked) / 1e6);
        if (write(2, line, (size_t) n) < 0) log_collections = false;
    }
}

/* The heap must be locked. */
static void collect(void) { with_registers_saved(collect_now); }

void eer_gc_collect(void) {
    eer_stack_probe();
    lock(&heap.lock);
    collect();
    unlock(&heap.lock);
}

/* ----- making objects ----- */

static EER_NORETURN void out_of_memory(void) {
    heap.max = heap.used + 4 * MB / BLOCK;
    unlock(&heap.lock);
    eer_throw_out_of_memory();
}

/* Moves the end of the heap to block `end` if it is not that far yet. */
static bool extend(size_t end) {
    if (end > heap.reserved) return false;
    if (end > heap.committed) {
        size_t old = heap.committed, n = (end - old + COMMIT_STEP - 1) / COMMIT_STEP * COMMIT_STEP;
        if (n > heap.reserved - old) n = heap.reserved - old;
        if (!os_commit((void *) block_address((u32) old), n * BLOCK)) return false;
        if (!os_commit(state_of(block_address((u32) old)), n * BLOCK / GRAIN)) return false;
        if (!os_commit(&heap.block[old], n * sizeof(Block))) return false;
        heap.committed = (u32) (old + n);
    }
    if (end > heap.end) heap.end = (u32) end;
    return true;
}

/* Returns a block with free cells, or 0. */
static u32 find_cells(bool leaf, u32 class) {
    u32 *list = &heap.cells[leaf][class], b = *list;
    if (b) {
        *list = (u32) heap.block[b].link;
        return b;
    }
    if (heap.used >= heap.max) return 0;
    while (heap.free < heap.end && heap.block[heap.free].kind != FREE) heap.free++;
    if (!extend(heap.free + 1)) return 0;
    heap.used++;
    b = heap.free++;
    Block *block = &heap.block[b];
    block->kind = CELLS;
    block->class = (u8) class;
    block->leaf = leaf;
    block->free = (u16) (BLOCK / cell_size[class] * cell_size[class]);
    return b;
}

/* Gives this thread another block with free cells. */
static void take_block(bool leaf, u32 class) {
    lock(&heap.lock);
    if (heap.allocated >= heap.budget) collect();
    u32 b;
    for (bool collected = false; !(b = find_cells(leaf, class)); collected = true) {
        if (collected) out_of_memory();
        collect();
    }
    Block *block = &heap.block[b];
    size_t size = cell_size[class];
    self.cursor[leaf][class] = (Cursor) {block_address(b), block_address(b) + BLOCK / size * size, block->dirty > 0};
    block->dirty = BLOCK / GRAIN;
    heap.allocated += block->free;
    unlock(&heap.lock);
}

/* With EER_GC_STRESS=n, every n-th object causes a collection. To count them, there is only ever one
 * cell ready for use. */
static size_t stress;
static _Atomic size_t stress_count;

/* Gets the next free cells of this thread's block ready for use. Returns false if there are none. */
static bool prepare_cells(bool leaf, u32 class) {
    size_t size = cell_size[class];
    Cursor *cursor = &self.cursor[leaf][class];
    uintptr_t from = cursor->next, end = cursor->end;
    /* `s[p / GRAIN]` is the state of p. This loop runs for every object, so it must be short. */
    u8 *s = (u8 *) ((uintptr_t) heap.state - heap.base / GRAIN);
    while (from != end && s[from / GRAIN]) from += size;
    cursor->next = from;
    if (from == end) return false;
    uintptr_t p = from, stop = from + (stress ? 1 : (CHUNK + size - 1) / size) * size;
    if (stop > end) stop = end;
    u8 state = OBJECT | (leaf ? LEAF : 0);
    if (size % GRAIN == 0) {
        do {
            s[p / GRAIN] = state;
            p += size;
        } while (p != stop && !s[p / GRAIN]);
    } else {
        do {
            s[p / GRAIN] = state | (p & HALF);
            p += size;
        } while (p != stop && !s[p / GRAIN]);
    }
    memory_taken(from, p - from);
    if (cursor->dirty) {
        memset((void *) from, 0, p - from);
        /* What comes after the next two steps should be in the cache by the time it is needed. */
        for (uintptr_t next = p + 2 * CHUNK; next < p + 3 * CHUNK; next += 64) __builtin_prefetch((void *) next, 1);
    }
    /* Whoever gets hold of a new object must not see what was there before. */
    atomic_thread_fence(memory_order_release);
    eer_bump[leaf][class] = (EerBump) {from, p};
    cursor->next = p;
    return true;
}

/* Returns the start of a gap between big objects, which may go beyond the end of the heap. Gaps only
 * appear in a collection, so each search goes on where the last one for a similar size ended. */
static uintptr_t find_gap(size_t size) {
    uintptr_t *cursor = &heap.gap[63 - __builtin_clzll(size)], gap = *cursor, p = gap;
    while (p - gap < size && p < block_address(heap.end)) {
        u32 b = block_at(p);
        uintptr_t end = block_address(b + 1);
        if (heap.block[b].kind == BIG) {
            if (end > gap + size) end = gap + size;
            p = next_big(p, end);
            if (p != end) gap = p += big_size(p);
        } else {
            p = end;
            if (heap.block[b].kind == CELLS) gap = p;
        }
    }
    *cursor = gap;
    return gap;
}

/* Finds room for a big object, or returns 0. Everything from *clean on is known to be zero. */
static uintptr_t take_gap(size_t size, uintptr_t *clean) {
    if (size > heap.max * BLOCK) return 0;
    uintptr_t p = find_gap(size), end = p + size;
    u32 first = block_at(p), last = block_at(end - 1), more = 0;
    if (!extend((size_t) last + 1)) return 0;
    for (u32 b = first; b <= last; b++) more += heap.block[b].kind == FREE;
    if (more > heap.max - heap.used) return 0;
    *clean = p;
    for (u32 b = first; b <= last; b++) {
        Block *block = &heap.block[b];
        uintptr_t start = block_address(b), stop = b == last ? end : start + BLOCK;
        if (block->dirty > 0 && start + block->dirty * GRAIN > p) *clean = start + block->dirty * GRAIN;
        if (start + block->dirty * GRAIN < stop) block->dirty = (u16) ((stop - start) / GRAIN);
        if (b > first) block->link = p;
        else if (block->kind == FREE) block->link = 0;
        block->kind = BIG;
    }
    if (*clean > end) *clean = end;
    heap.used += more;
    /* Big objects should lie next to each other, like rows of a matrix. At the same place in many
     * different blocks, they would all compete for the same part of the cache. */
    for (u32 b = last + 1; more > 0 && b < last + MB / BLOCK && heap.used < heap.max && extend((size_t) b + 1) && heap.block[b].kind == FREE; b++) {
        heap.block[b].kind = BIG;
        heap.block[b].link = 0;
        heap.used++;
    }
    set_big_size(p, size);
    *state_of(p) = NEW;
    heap.allocated += size;
    return p;
}

static void *new_big(const EerType *type, size_t size) {
    size = (size + GRAIN - 1) & -(size_t) GRAIN;
    lock(&heap.lock);
    if (heap.allocated >= heap.budget) collect();
    uintptr_t clean, p = take_gap(size, &clean);
    if (!p) {
        collect();
        p = take_gap(size, &clean);
        if (!p) out_of_memory();
    }
    unlock(&heap.lock);
    /* Clearing can take long, so other threads may collect in the meantime. */
    memory_taken(p, size);
    memset((void *) p, 0, clean - p);
    *(const EerType **) p = type;
    EER_PUBLISH();
    atomic_thread_fence(memory_order_release);
    *state_of(p) = OBJECT | (eer_is_leaf(type) ? LEAF : 0);
    return (void *) p;
}

static inline void *take_cell(EerBump *bump, const EerType *type, size_t size) {
    uintptr_t p = bump->next;
    __asm__ volatile("" : "+r"(p) : : "memory"); /* see `eer_new` */
    bump->next = p + size;
    atomic_signal_fence(memory_order_release);
    *(const EerType **) p = type;
    EER_PUBLISH();
    return (void *) p;
}

/* When no cell is ready, or the object is too big for one. */
static NOINLINE void *new_cell(const EerType *type, size_t size) {
    eer_stack_probe();
    if (EER_UNLIKELY(stress) && atomic_fetch_add(&stress_count, 1) % stress == 0) eer_gc_collect();
    if (size > CELL_MAX) return new_big(type, size);
    bool leaf = eer_is_leaf(type);
    u32 class = class_of[(size + 7) / 8];
    EerBump *bump = &eer_bump[leaf][class];
    while (bump->next == bump->limit) {
        begin_busy();
        bool found = prepare_cells(leaf, class);
        end_busy();
        if (!found) take_block(leaf, class);
    }
    return take_cell(bump, type, cell_size[class]);
}

NOINLINE void *eer_new_slow(const EerType *type, size_t size) {
    /* All objects above EER_INLINE_MAX come here. For most of them, a cell is ready. */
    if (EER_LIKELY(size <= CELL_MAX)) {
        u32 class = class_of[(size + 7) / 8];
        EerBump *bump = &eer_bump[eer_is_leaf(type)][class];
        if (EER_LIKELY(bump->next != bump->limit)) return take_cell(bump, type, cell_size[class]);
    }
    return new_cell(type, size);
}

/* ----- start ----- */

void eer_gc_add_roots(void *start, void *end) {
    eer_stack_probe();
    lock(&heap.lock);
    if (root_count == MAX_ROOTS) abort();
    roots[root_count++] = (Range) {start, end};
    unlock(&heap.lock);
}

void eer_gc_add_thread_roots(void *start, void *end) {
    if (self.root_count == THREAD_ROOTS) abort();
    self.roots[self.root_count] = (Range) {start, end};
    atomic_signal_fence(memory_order_release);
    self.root_count++;
}

/* Reads a number or a size such as `512m` from an environment variable. */
/* For the class Runtime: the memory of the heap, what of it is free, and how large it may become. */
i64 eer_gc_memory(i32 what) {
    i64 total = (i64) heap.used * BLOCK, taken = (i64) (heap.live + heap.allocated);
    if (what == 0) return total;
    return what == 1 ? (total > taken ? total - taken : 0) : (i64) heap.max * BLOCK;
}

static size_t from_env(const char *name, size_t otherwise) {
    const char *text = getenv(name);
    if (!text || !*text) return otherwise;
    char *unit;
    size_t size = strtoull(text, &unit, 10);
    switch (*unit | 32) {
        case 't': size <<= 10; /* fall through */
        case 'g': size <<= 10; /* fall through */
        case 'm': size <<= 10; /* fall through */
        case 'k': size <<= 10;
    }
    return size;
}

void eer_gc_init(void) {
    for (u32 c = 2, size = 0; c < CLASSES; c++) {
        inverse[c] = UINT32_MAX / cell_size[c] + 1;
        for (; size <= cell_size[c]; size += 8) class_of[size / 8] = (u8) c;
    }

    /* The two tables come first, then the heap. */
    uintptr_t p = 0;
    size_t size = (size_t) 1 << 40;
    while (!(p = os_reserve(size + size / GRAIN + size / BLOCK * sizeof(Block) + 3 * HUGE_PAGE))) {
        size /= 2;
        if (size < 64 * MB) eer_throw_out_of_memory();
    }
    heap.state = (u8 *) ((p + HUGE_PAGE - 1) & -HUGE_PAGE);
    heap.block = (Block *) (heap.state + size / GRAIN);
    heap.base = ((uintptr_t) (heap.block + size / BLOCK) + HUGE_PAGE - 1) & -HUGE_PAGE;
    heap.reserved = (u32) (size / BLOCK);
    /* Small programs start faster without huge pages. */
    os_use_huge_pages((void *) (heap.base + HUGE_PAGE), size - HUGE_PAGE);
    os_use_huge_pages(heap.state + HUGE_PAGE, size / GRAIN - HUGE_PAGE);

    size_t max = from_env("EER_HEAP_MAX", os_memory() / 4 * 3) / BLOCK;
    heap.max = max < heap.reserved ? (u32) max : heap.reserved;
    heap.usual_max = heap.max;
    heap.budget = MIN_BUDGET;
    heap.free = 1;
    for (u32 i = 0; i < sizeof heap.gap / sizeof *heap.gap; i++) heap.gap[i] = block_address(1);
    log_collections = from_env("EER_GC_LOG", 0) != 0;
    stress = from_env("EER_GC_STRESS", 0);
    u32 processors = os_processors();
    max_workers = (u32) from_env("EER_GC_THREADS", processors < MAX_WORKERS ? processors : MAX_WORKERS);
    if (max_workers > MAX_WORKERS) max_workers = MAX_WORKERS;
    if (!extend(1) || !new_marker(&marker[0])) eer_throw_out_of_memory();
    last_end = os_now();

    make_gates();
#ifndef _WIN32
    struct sigaction action = {.sa_sigaction = on_stop_signal, .sa_flags = SA_RESTART | SA_SIGINFO | SA_ONSTACK};
    sigfillset(&action.sa_mask);
    sigaction(STOP_SIGNAL, &action, NULL);
#endif
}
