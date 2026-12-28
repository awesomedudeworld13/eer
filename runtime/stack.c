/* The stacks of threads, and what happens when one is full.
 *
 * The stack of a thread has these parts, from the lowest address to the highest:
 *
 *   signals   the signal handler runs here, because the thread may have no space left elsewhere
 *   guard     never accessible
 *   reserve   eer_throw_stack_overflow runs here
 *   closed    can only be read
 *   program   used by the program, from the top down
 *
 * The stack is full when the program writes to the closed part. The thread then continues in the
 * reserve, which cannot be in use yet. The closed part always stays closed, so there is nothing to
 * clean up when the exception is caught, and the stack may overflow any number of times. It can be
 * read because the garbage collector goes through everything from the stack pointer to the top.
 *
 * On Windows this works differently, see windows.c. */

#ifndef _GNU_SOURCE
#define _GNU_SOURCE
#endif
#include "stack.h"
#include "trace.h"
#include <stdlib.h>

_Thread_local char *eer_stack_low, *eer_stack_high;

#ifdef EER_HAS_TRACES

#include <string.h>
#include <unistd.h>
#ifdef _WIN32
#include <malloc.h>
typedef CONTEXT Registers;
#else
#include <signal.h>
#include <sys/mman.h>
#include <ucontext.h>
typedef mcontext_t Registers;

/* All sizes are multiples of 64 KB, which is the largest size of a page. */
#define STACK_SIGNALS ((size_t) 64 << 10)
#define STACK_GUARD ((size_t) 1 << 20)
#define STACK_RESERVE ((size_t) 256 << 10)
#define STACK_CLOSED ((size_t) 1 << 20) /* a function whose variables take more than this could skip it */
#define STACK_EXTRA (STACK_SIGNALS + STACK_GUARD + STACK_RESERVE + STACK_CLOSED)
#define STACK_PROBE ((size_t) 64 << 10)
#endif

/* ----- the registers of the interrupted code ----- */

#ifdef __x86_64__

#ifdef _WIN32
#define CONTEXT_PC(m) (m)->Rip
#define CONTEXT_SP(m) (m)->Rsp
#define CONTEXT_FP(m) (m)->Rbp
#else
#define CONTEXT_PC(m) (m)->gregs[REG_RIP]
#define CONTEXT_SP(m) (m)->gregs[REG_RSP]
#define CONTEXT_FP(m) (m)->gregs[REG_RBP]
#endif

/* Whether the instruction is the one with which functions store the frame pointer: push %rbp */
static bool stores_frame(const void *pc) { return *(const u8 *) pc == 0x55; }

/* Where a function returns to that has not stored anything on the stack. */
static uintptr_t return_address(const Registers *m) { return *(const uintptr_t *) CONTEXT_SP(m); }

#else

#define CONTEXT_PC(m) (m)->pc
#define CONTEXT_SP(m) (m)->sp
#define CONTEXT_FP(m) (m)->regs[29]

/* stp x29, x30, [sp, #n], with or without a change of sp */
static bool stores_frame(const void *pc) { return (*(const u32 *) pc & 0xFF407FFF) == 0xA9007BFD; }

static uintptr_t return_address(const Registers *m) { return m->regs[30]; }

#endif

/* ----- bad memory accesses ----- */

/* The program ends after this, but it still runs in a signal handler, where printf may not be used. */
static void print_text(const char *text) { write(2, text, strlen(text)); }

static void print_number(u64 v, u32 base) {
    char digits[20];
    size_t n = sizeof digits;
    do {
        digits[--n] = "0123456789abcdef"[v % base];
        v /= base;
    } while (v);
    write(2, digits + n, sizeof digits - n);
}

#define SHOWN_CALLS 10

static void print_calls(const Registers *m) {
    void *calls[SHOWN_CALLS] = {(void *) (CONTEXT_PC(m) + 1)};
    EerPlaces places[SHOWN_CALLS];
#ifdef _WIN32
    i32 n = eer_trace_from(m, calls, SHOWN_CALLS, eer_stack_low, eer_stack_high);
    calls[0] = (void *) (CONTEXT_PC(m) + 1);
#else
    char *sp = (char *) CONTEXT_SP(m);
    if (sp >= eer_stack_low && sp < eer_stack_high) calls[1] = (void *) return_address(m);
    i32 n = 2 + eer_trace_follow((void *) CONTEXT_FP(m), calls + 2, SHOWN_CALLS - 2, eer_stack_low, eer_stack_high);
#endif
    eer_trace_find(calls, n, places);
    for (i32 i = 0; i < n; i++) {
        /* The second one is only needed if the C library was called: many of its functions store no frame. */
#ifndef _WIN32
        if (i == 1 && places[0][0].file) continue;
#endif
        for (const EerPlace *place = places[i]; place->file; place++) {
            print_text("    at ");
            print_text(place->file);
            print_text(":");
            print_number((u64) place->line, 10);
            print_text("\n");
        }
    }
}

#ifdef _WIN32
#include "windows.c"
#else

/* ----- stack overflows ----- */

/* Lets the thread continue in eer_throw_stack_overflow, as if the current instruction had called it. */
static void throw_overflow(mcontext_t *m) {
    uintptr_t *sp = (uintptr_t *) (eer_stack_low + STACK_RESERVE);
    if (stores_frame((const void *) CONTEXT_PC(m))) {
        /* Without the pair that this would have stored, the caller is missing in the trace. */
        *--sp = return_address(m);
        *--sp = CONTEXT_FP(m);
        CONTEXT_FP(m) = (uintptr_t) sp;
    }
    /* A trace shows the line of the byte before the return address. */
#ifdef __x86_64__
    *--sp = CONTEXT_PC(m) + 1;
    m->gregs[REG_EFL] &= ~0x400; /* functions expect that strings are copied forwards */
#else
    m->regs[30] = CONTEXT_PC(m) + 1;
#endif
    CONTEXT_SP(m) = (uintptr_t) sp;
    CONTEXT_PC(m) = (uintptr_t) eer_throw_stack_overflow;
}

__attribute__((noinline)) void eer_stack_probe(void) {
    *((volatile char *) __builtin_frame_address(0) - STACK_PROBE) = 0;
}

/* ----- signals ----- */

static void on_bad_access(int number, siginfo_t *info, void *context) {
    mcontext_t *m = &((ucontext_t *) context)->uc_mcontext;
    uintptr_t low = (uintptr_t) eer_stack_low, sp = CONTEXT_SP(m), address = (uintptr_t) info->si_addr;
    /* There is no address if the system wanted to call another signal handler, but had no space for it. */
    if (info->si_code == SI_KERNEL) address = sp - STACK_PROBE;
    /* Functions do not write far below the stack pointer, so that would be something else. */
    if (low && info->si_code > 0 && address + STACK_PROBE + 4096 >= sp) {
        if (address - (low + STACK_RESERVE) < STACK_CLOSED) {
            throw_overflow(m);
            return;
        }
        if (address - (low - STACK_GUARD) < STACK_GUARD) {
            print_text("StackOverflowError: the stack is full\n");
            _exit(1);
        }
    }
    if (info->si_code > 0) {
        print_text("the program used memory that it may not use, at ");
        print_text(info->si_code == SI_KERNEL ? "an unknown address" : "address 0x");
        if (info->si_code != SI_KERNEL) print_number(address, 16);
        print_text("\n");
        print_calls(m); /* if this fails as well, the system ends the program, because the signal is blocked */
    }
    signal(number, SIG_DFL);
    raise(number); /* takes effect at the end of this function */
}

static void install_handler(void) {
    struct sigaction action = {.sa_sigaction = on_bad_access, .sa_flags = SA_SIGINFO | SA_ONSTACK};
    sigfillset(&action.sa_mask);
    sigaction(SIGSEGV, &action, NULL);
    sigaction(SIGBUS, &action, NULL);
}

/* ----- parts of the stack ----- */

static void divide_stack(void) {
    pthread_attr_t attr;
    void *low;
    size_t size;
    if (pthread_getattr_np(pthread_self(), &attr) != 0) return;
    pthread_attr_getstack(&attr, &low, &size);
    pthread_attr_destroy(&attr);
    eer_stack_low = (char *) low + STACK_SIGNALS + STACK_GUARD;
    mprotect(eer_stack_low - STACK_GUARD, STACK_GUARD, PROT_NONE);
    mprotect(eer_stack_low + STACK_RESERVE, STACK_CLOSED, PROT_READ);
    sigaltstack(&(stack_t) {.ss_sp = low, .ss_size = STACK_SIGNALS}, NULL);
}

/* The C library may use the memory again for another thread. */
static void restore_stack(void) {
    if (!eer_stack_low) return;
    sigaltstack(&(stack_t) {.ss_flags = SS_DISABLE}, NULL);
    mprotect(eer_stack_low - STACK_GUARD, STACK_GUARD + STACK_RESERVE + STACK_CLOSED, PROT_READ | PROT_WRITE);
    eer_stack_low = NULL;
}

#endif

#else

/* On other systems, the program simply ends when a stack is full. */
#define STACK_EXTRA ((size_t) 0)
static void install_handler(void) {}
static void divide_stack(void) {}
static void restore_stack(void) {}
void eer_stack_probe(void) {}

#endif

/* ----- threads ----- */

typedef struct ThreadStart {
    void (*run)(void *);
    void *arg;
} ThreadStart;

/* This has a frame of its own, so that everything the program stores is below it. */
static __attribute__((noinline)) void run_below(const ThreadStart *start) {
    eer_stack_high = __builtin_frame_address(0);
    start->run(start->arg);
    eer_stack_high = NULL;
}

#ifdef _WIN32
static DWORD WINAPI thread_main(void *p) {
#else
static void *thread_main(void *p) {
#endif
    ThreadStart start = *(ThreadStart *) p;
    free(p);
    divide_stack();
    run_below(&start);
    restore_stack();
    return 0;
}

bool eer_start_on_stack(EerThreadHandle *thread, void (*run)(void *), void *arg, size_t size) {
    ThreadStart *start = malloc(sizeof *start);
    if (!start) return false;
    *start = (ThreadStart) {run, arg};
#ifdef _WIN32
    *thread = CreateThread(NULL, STACK_EXTRA + size, thread_main, start, STACK_SIZE_PARAM_IS_A_RESERVATION, NULL);
    bool started = *thread != NULL;
#else
    pthread_attr_t attr;
    pthread_attr_init(&attr);
    pthread_attr_setstacksize(&attr, STACK_EXTRA + ((size + 0xFFFF) & ~(size_t) 0xFFFF));
    bool started = pthread_create(thread, &attr, thread_main, start) == 0;
    pthread_attr_destroy(&attr);
#endif
    if (!started) free(start);
    return started;
}

bool eer_run_on_stack(void (*run)(void *), void *arg, size_t size) {
    install_handler();
    EerThreadHandle thread;
    if (!eer_start_on_stack(&thread, run, arg, size)) return false;
#ifdef _WIN32
    return WaitForSingleObject(thread, INFINITE) == WAIT_OBJECT_0;
#else
    return pthread_join(thread, NULL) == 0;
#endif
}
