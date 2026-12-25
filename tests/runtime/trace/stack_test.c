/* Stack overflows that the program catches and survives. */

#define _GNU_SOURCE
#include "check.h"
#include <pthread.h>
#include <signal.h>
#include <ucontext.h>
#include <unistd.h>

#define MAX_TRACE 64
static __thread void *trace[MAX_TRACE]; /* the first entry is in eer_throw_stack_overflow, the second one in `way` */
static __thread i32 length;
static __thread jmp_buf *handler;
static __thread u32 caught, in_reserve;
static __thread bool read_all;
static volatile int zero;
static volatile u64 sink;

/* Plays the part of the runtime. */
EER_NORETURN void eer_throw_stack_overflow(void) {
    char *here = __builtin_frame_address(0);
    CHECK((uintptr_t) here % 16 == 0, "the stack is not aligned");
    CHECK(here > eer_stack_low && here < eer_stack_low + (256 << 10), "not in the reserve");
    sigset_t blocked;
    pthread_sigmask(SIG_SETMASK, NULL, &blocked);
    CHECK(!sigismember(&blocked, SIGSEGV) && !sigismember(&blocked, SIGUSR1), "signals are still blocked");
    length = eer_trace_capture(trace, MAX_TRACE, eer_stack_low, eer_stack_high);
    if (read_all) { /* as the garbage collector does */
        u64 sum = 0;
        for (u64 *p = (u64 *) here; p < (u64 *) eer_stack_high; p++) sum += *p;
        sink = sum;
    }
    caught++;
    longjmp(*handler, 1);
}

/* ----- ways to use up the stack ----- */

static NOINLINE int small_frames(int n) {
    int result = small_frames(n + 1);
    return result + zero;
}

#define FRAMES(name, size)                          \
    static NOINLINE int name(int n) {               \
        volatile char data[size];                   \
        data[n % (size)] = (char) n;                \
        int result = name(n + 1);                   \
        return result + data[(n * 7) % (size)];     \
    }
FRAMES(medium_frames, 3000)
FRAMES(large_frames, 100000)
FRAMES(frames_larger_than_the_reserve, 400000)
FRAMES(frames_of_almost_1_mb, 1000000)

/* Most of the overflows happen inside snprintf, which needs much more stack than this function. */
static NOINLINE int in_snprintf(int n) {
    char text[40];
    int size = snprintf(text, sizeof text, "%d %s %.17g", n, "text", n / 3.0);
    return in_snprintf(n + 1) + size + zero;
}

static NOINLINE int in_malloc(int n) {
    void *p = malloc(100 + n % 5000);
    ((char *) p)[0] = 1;
    free(p);
    return in_malloc(n + 1) + zero;
}

static NOINLINE int alloca_frames(int n) {
    volatile char *p = __builtin_alloca(100 + n % 30000);
    p[0] = 1;
    return alloca_frames(n + 1) + p[zero];
}

static int (*const ways[])(int) = {
    small_frames, medium_frames, large_frames, frames_larger_than_the_reserve, frames_of_almost_1_mb, in_snprintf,
    alloca_frames};
#define WAYS (sizeof ways / sizeof *ways)

/* Overflows the stack `times` times in a row, and catches it each time. */
static void overflow(int (*way)(int), u32 times) {
    jmp_buf here, *outer = handler;
    handler = &here;
    u32 before = caught;
    for (volatile u32 i = 0; i < times; i++) {
        if (setjmp(here) == 0) way(0);
    }
    handler = outer;
    CHECK(caught - before == times, "caught %u of %u", caught - before, times);
}

/* ----- tests ----- */

static void many_times(void *times) {
    for (size_t i = 0; i < WAYS; i++) overflow(ways[i], *(u32 *) times);
}

static void few_times(void *p) {
    read_all = true;
    for (size_t i = 0; i < WAYS; i++) overflow(ways[i], 1);
}

/* Like `try { f(); } finally { f(); }` in every call: the handlers are close to the end of the stack,
 * and the stack overflows again and again in them. */
static __thread u32 finally_runs;
static NOINLINE void nested(int depth) {
    jmp_buf here, *outer = handler;
    volatile bool threw = false;
    if (setjmp(here) == 0) {
        handler = &here;
        nested(depth + 1);
    } else {
        threw = true;
    }
    handler = &here;
    if (setjmp(here) == 0) {
        finally_runs++;
        if (finally_runs < 20000) nested(depth + 1);
    }
    handler = outer;
    if (threw && finally_runs < 20000) longjmp(*outer, 1);
}

static void handlers_near_the_end(void *p) {
    jmp_buf here;
    handler = &here;
    if (setjmp(here) == 0) nested(0);
    CHECK(finally_runs >= 20000, "only %u runs", finally_runs);
    CHECK(caught > 10000, "only %u overflows", caught);
}

/* The trace shows every call exactly once, whatever instruction caused the overflow. */
#line 1000 "recursion.eer"
static int ping(int n);
static NOINLINE int pong(int n) {
    return ping(n + 1) + zero;
}
static NOINLINE int ping(int n) {
    volatile char some[24];
    some[n % 24] = 1;
    return pong(n + 1) + some[zero];
}
#line 135 "stack_test.c"

static void traces(void *p) {
    for (int shift = 0; shift < 400; shift += 8) {
        jmp_buf here;
        handler = &here;
        volatile char *moved = __builtin_alloca((size_t) shift + 1);
        moved[0] = 1;
        if (setjmp(here) == 0) ping(0);
        EerPlaces places[MAX_TRACE];
        length--;
        eer_trace_find(trace + 1, length, places);
        CHECK(length == MAX_TRACE - 1, "the trace has only %d entries", length);
        /* The first entry may be any line of the function in which it happened; then calls alternate. */
        bool in_ping = places[0]->line >= 1004;
        CHECK(places[0]->file && strcmp(places[0]->file, "recursion.eer") == 0, "wrong file %s", places[0]->file);
        CHECK(places[0]->line >= 1001 && places[0]->line <= 1008, "wrong line %d", places[0]->line);
        for (i32 i = 1; i < length; i++) {
            in_ping = !in_ping;
            CHECK(places[i]->line == (in_ping ? 1007 : 1002), "entry %d is line %d after line %d", i, places[i]->line, places[i - 1]->line);
        }
    }
}

/* Some of the overflows really happen inside the C library. */
static void inside_libc(void *p) {
    u32 inside = 0;
    for (u32 i = 0; i < 200; i++) {
        jmp_buf here;
        handler = &here;
        volatile char *moved = __builtin_alloca(i * 16 % 1000 + 1);
        moved[0] = 1;
        if (setjmp(here) == 0) in_snprintf(0);
        EerPlaces place;
        eer_trace_find(trace + 1, 1, &place);
        inside += place->file == NULL;
    }
    CHECK(inside > 100, "only %u of 200 overflows were inside libc", inside);
}

/* With one thread, malloc takes no locks, so an overflow in it does no harm. eer_stack_probe avoids it. */
static NOINLINE int probe_and_malloc(int n) {
    eer_stack_probe();
    return in_malloc == NULL ? 0 : (free(malloc(5000)), probe_and_malloc(n + 1) + zero);
}

static void probes(void *p) {
    for (u32 i = 0; i < 300; i++) {
        jmp_buf here;
        handler = &here;
        if (setjmp(here) == 0) probe_and_malloc(0);
        EerPlaces places[2];
        eer_trace_find(trace + 1, 2, places);
        CHECK(places[0]->file && strcmp(places[0]->file, "stack.c") == 0, "the overflow was not in eer_stack_probe");
        CHECK(places[1]->file && strcmp(places[1]->file, "stack_test.c") == 0, "wrong caller");
    }
}

/* Signals arrive while the stack is nearly full. There may be no space for a handler that runs on this
 * very stack: then the signal is lost, but the program gets a StackOverflowError and goes on.
 *
 * A garbage collector that waits for the answer to its signal needs SA_ONSTACK, with which none is lost.
 * Its handler reads the stack from the interrupted stack pointer on. */
static _Atomic u32 answers;
static _Atomic bool signals_sent;

static void on_stop(int number, siginfo_t *info, void *context) {
#ifdef __x86_64__
    char *sp = (char *) ((ucontext_t *) context)->uc_mcontext.gregs[REG_RSP] - 128;
#else
    char *sp = (char *) ((ucontext_t *) context)->uc_mcontext.sp;
#endif
    u64 sum = 0;
    for (u64 *p = (u64 *) ((uintptr_t) sp & ~(uintptr_t) 7); p < (u64 *) eer_stack_high; p++) sum += *p;
    sink = sum;
    answers++;
}

static bool send_and_wait(pthread_t thread) {
    u32 before = answers;
    pthread_kill(thread, SIGPWR);
    for (f64 limit = now() + 0.3; answers == before;) {
        if (now() > limit) return false;
    }
    return true;
}

static u32 lost;
static void *send_signals(void *thread) {
    for (u32 i = 0; i < 3000 && lost == 0; i++) lost += !send_and_wait(*(pthread_t *) thread);
    signals_sent = true;
    return NULL;
}

static void with_signals(void *flags) {
    struct sigaction action = {.sa_sigaction = on_stop, .sa_flags = SA_SIGINFO | *(int *) flags};
    sigaction(SIGPWR, &action, NULL);
    pthread_t self = pthread_self(), sender;
    lost = 0;
    signals_sent = false;
    pthread_create(&sender, NULL, send_signals, &self);
    while (!signals_sent) {
        overflow(in_snprintf, 1);
        finally_runs = 19000; /* stays close to the end of the stack for a while */
        jmp_buf here;
        handler = &here;
        if (setjmp(here) == 0) nested(0);
    }
    pthread_join(sender, NULL);
}

/* ----- resources ----- */

static long resident_kb(void) {
    long size, resident;
    FILE *f = fopen("/proc/self/statm", "r");
    fscanf(f, "%ld %ld", &size, &resident);
    fclose(f);
    return resident * (sysconf(_SC_PAGESIZE) / 1024);
}

static i32 mappings(void) {
    i32 n = 0;
    FILE *f = fopen("/proc/self/maps", "r");
    for (int c; (c = getc(f)) != EOF;) n += c == '\n';
    fclose(f);
    return n;
}

static void use_and_overflow(void *p) { overflow(small_frames, 1); }

static void no_leaks(void) {
    long memory = 0;
    i32 maps = 0;
    for (u32 i = 0; i < 300; i++) {
        /* The C library keeps small stacks for later, but not the large ones. */
        EerThreadHandle thread;
        CHECK(eer_start_on_stack(&thread, use_and_overflow, NULL, i % 10 ? 1 << 20 : 60 << 20), "no thread");
        if (i % 3) pthread_join(thread, NULL);
        else pthread_detach(thread);
        if (i == 100) memory = resident_kb(), maps = mappings();
    }
    usleep(50000);
    CHECK(resident_kb() < memory + 5000, "memory grew from %ld KB to %ld KB", memory, resident_kb());
    CHECK(mappings() < maps + 30, "the number of mappings grew from %d to %d", maps, mappings());
}

/* Pages are only used once they are touched. */
static void untouched(void *p) { *(long *) p = resident_kb(); }

#define RUN(function, arg, size) CHECK(eer_run_on_stack(function, arg, size), "no thread")

int main(int count, char **args) {
    RUN(traces, NULL, 256 << 10);
    long before = resident_kb(), during;
    RUN(untouched, &during, (size_t) 1 << 30);
    CHECK(during < before + 300, "1 GB of stack takes %ld KB", during - before);
    RUN(few_times, NULL, 128 << 20);
    RUN(many_times, &(u32) {1000}, 128 << 10);
    RUN(handlers_near_the_end, NULL, 256 << 10);
    RUN(inside_libc, NULL, 256 << 10);
    RUN(probes, NULL, 256 << 10);
    RUN(with_signals, &(int) {0}, 64 << 10);
    printf("  near the end of the stack, signals are %slost without SA_ONSTACK", lost ? "" : "not ");
    RUN(with_signals, &(int) {SA_ONSTACK}, 64 << 10);
    printf(" and %slost with it\n", lost ? "" : "not ");
    CHECK(lost == 0, "signals were lost");
    EerThreadHandle threads[4];
    for (i32 i = 0; i < 4; i++) {
        CHECK(eer_start_on_stack(&threads[i], many_times, &(u32) {300}, (size_t) (64 << i) << 10), "no thread");
    }
    for (i32 i = 0; i < 4; i++) pthread_join(threads[i], NULL);
    no_leaks();
    return failures != 0;
}
