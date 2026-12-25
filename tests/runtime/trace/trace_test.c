/* Traces through functions whose lines come from several files, as in compiled Eer programs. */

#include "check.h"

EER_NORETURN void eer_throw_stack_overflow(void) { abort(); }

static __thread void *trace[64];
static __thread i32 length;
static __thread jmp_buf caught;
static volatile int zero;

/* Like the function of the runtime that throws an exception. */
#line 100 "runtime.c"
EER_NORETURN NOMERGE static void throw_it(void) {
    length = eer_trace_capture(trace, 64, eer_stack_low, eer_stack_high);
    longjmp(caught, 1);
}

/* The call that never returns is the last instruction of this function, so the return address already
 * belongs to the function after it. */
static NOINLINE void ends_with_call(int x) {
#line 12 "program.eer"
    throw_it();
}
#line 900 "wrong.eer"
static NOINLINE int after_it(int x) { return x + zero; }

static inline __attribute__((always_inline)) int inlined(int x) {
#line 31 "sub/dir/util.eer"
    if (x > zero) ends_with_call(x);
#line 32 "sub/dir/util.eer"
    return x;
}

static NOINLINE int middle(int x) {
#line 20 "program.eer"
    int y = after_it(x);
#line 21 "program.eer"
    y += inlined(y);
#line 22 "program.eer"
    return y + zero;
}

/* Another file with the same name, in another directory. */
static NOINLINE int other_util(int x) {
#line 7 "/home/someone/other/util.eer"
    int y = middle(x);
#line 8 "/home/someone/other/util.eer"
    return y + zero;
}

/* The throw is in a cold part of the function, which compilers move elsewhere. */
static NOINLINE int element(const int *a, int i, int n) {
#line 50 "arrays.eer"
    if (__builtin_expect(i >= n, 0)) throw_it();
#line 51 "arrays.eer"
    return a[i];
}

static NOINLINE int loop(const int *a, int n) {
    int sum = 0;
    for (int i = 0; i <= n; i++) {
#line 61 "arrays.eer"
        sum += element(a, i, n);
#line 62 "arrays.eer"
        sum ^= zero;
    }
    return sum;
}

/* A line far away from the others needs a larger step in the line table. */
static NOINLINE int far_line(int x) {
#line 1999999 "long.eer"
    if (x > zero) throw_it();
#line 3 "long.eer"
    return x + zero;
}

/* Compilers like to make one call out of these, and one function out of the next two. */
static NOINLINE int equal_throws(int a, int b) {
#line 70 "equal.eer"
    if (a > zero) throw_it();
    a = far_line(a - 1);
#line 75 "equal.eer"
    if (b > zero) throw_it();
    return a + b;
}
#line 80 "equal.eer"
static NOINLINE int equal_1(int a) { if (a > zero) throw_it(); return a; }
#line 90 "equal.eer"
static NOINLINE int equal_2(int a) { if (a > zero) throw_it(); return a; }

#define ALWAYS static inline __attribute__((always_inline))
#line 1 "nested.eer"
ALWAYS void innermost(int x) { if (x > zero) throw_it(); }
#line 10 "nested.eer"
ALWAYS int inner(int x) {
    innermost(x);
    return x;
}
#line 20 "nested.eer"
ALWAYS int outer(int x) {
    return inner(x) + 1;
}
#line 30 "nested.eer"
static NOINLINE int nested(int x) {
    int y = inner(-x);
    y += outer(x);
    return y * 2;
}

#line 200 "main.eer"
static NOINLINE void run(void *what) {
    static const int numbers[3] = {1, 2, 3};
    if (setjmp(caught) == 0) {
#line 204 "main.eer"
        other_util(1);
    }
    check_places(what, trace, length,
        "runtime.c:101 program.eer:12 sub/dir/util.eer:31 "
#if DWARF == 4
        "program.eer:21 " /* the call that was replaced */
#endif
        "/home/someone/other/util.eer:7 main.eer:204 stack.c ");
#line 206 "main.eer"
    if (setjmp(caught) == 0) nested(1);
    check_places(what, trace, length, "runtime.c:101 nested.eer:1 "
#if DWARF == 4
        "nested.eer:11 nested.eer:21 nested.eer:32 "
#endif
        "main.eer:206 stack.c ");
#line 207 "main.eer"
    if (setjmp(caught) == 0) nested(-1);
    check_places(what, trace, length, "runtime.c:101 nested.eer:1 "
#if DWARF == 4
        "nested.eer:11 nested.eer:31 "
#endif
        "main.eer:207 stack.c ");
#line 210 "main.eer"
    if (setjmp(caught) == 0) loop(numbers, 3);
    check_places(what, trace, length, "runtime.c:101 arrays.eer:50 arrays.eer:61 main.eer:210 stack.c ");
#line 220 "main.eer"
    if (setjmp(caught) == 0) far_line(1);
    check_places(what, trace, length, "runtime.c:101 long.eer:1999999 main.eer:220 stack.c ");
#line 230 "main.eer"
    if (setjmp(caught) == 0) equal_throws(1, 0);
    check_places(what, trace, length, "runtime.c:101 equal.eer:70 main.eer:230 stack.c ");
#line 240 "main.eer"
    if (setjmp(caught) == 0) equal_throws(0, 1);
    check_places(what, trace, length, "runtime.c:101 equal.eer:75 main.eer:240 stack.c ");
#line 250 "main.eer"
    if (setjmp(caught) == 0) equal_1(1);
    check_places(what, trace, length, "runtime.c:101 equal.eer:80 main.eer:250 stack.c ");
#line 260 "main.eer"
    if (setjmp(caught) == 0) equal_2(1);
    check_places(what, trace, length, "runtime.c:101 equal.eer:90 main.eer:260 stack.c ");
}

#line 1 "trace_test.c"

/* Follows a chain that somebody has destroyed. */
static void broken_chains(void *what) {
    void *out[8];
    uintptr_t stack[16] = {0};
    char *low = (char *) stack, *high = (char *) (stack + 16);
    stack[2] = (uintptr_t) &stack[6], stack[3] = 111;
    stack[6] = (uintptr_t) &stack[2], stack[7] = 222; /* goes back down */
    CHECK(eer_trace_follow(&stack[2], out, 8, low, high) == 2 && out[1] == (void *) 222, "a loop");
    stack[6] = (uintptr_t) &stack[6]; /* to itself */
    CHECK(eer_trace_follow(&stack[2], out, 8, low, high) == 2, "the same frame again");
    stack[6] = (uintptr_t) &stack[10] + 3; /* not aligned */
    CHECK(eer_trace_follow(&stack[2], out, 8, low, high) == 2, "not aligned");
    stack[6] = (uintptr_t) &stack[15]; /* only half of the pair is on the stack */
    CHECK(eer_trace_follow(&stack[2], out, 8, low, high) == 2, "the last word");
    stack[6] = (uintptr_t) &stack[14], stack[14] = 8, stack[15] = 333;
    CHECK(eer_trace_follow(&stack[2], out, 8, low, high) == 3 && out[2] == (void *) 333, "the last pair");
    stack[6] = UINTPTR_MAX - 7;
    CHECK(eer_trace_follow(&stack[2], out, 8, low, high) == 2, "the highest address");
    CHECK(eer_trace_follow(&stack[2], out, 1, low, high) == 1, "not more than `max`");
    CHECK(eer_trace_follow(&stack[2], out, 0, low, high) == 0, "none");
    CHECK(eer_trace_follow(&stack[2], out, 8, NULL, NULL) == 0, "no stack");
    CHECK(eer_trace_follow((void *) 0x10, out, 8, low, high) == 0, "a wild frame pointer");
}

static void unknown_addresses(void *what) {
    int local;
    void *addresses[] = {NULL, (void *) 1, (void *) UINTPTR_MAX, &local, (void *) printf, (void *) memcpy, trace};
    check_places("addresses that are not in the program", addresses, 7, "?:0 ?:0 ?:0 ?:0 ?:0 ?:0 ?:0 ");
    eer_trace_find(NULL, 0, NULL);
}

#define THREADS 8

int main(void) {
    CHECK(eer_run_on_stack(run, "on the thread of main", 1 << 20), "no thread");
    EerThreadHandle threads[THREADS];
    for (i32 i = 0; i < THREADS; i++) {
        CHECK(eer_start_on_stack(&threads[i], run, "on other threads", 256 << 10), "no thread");
    }
    for (i32 i = 0; i < THREADS; i++) pthread_join(threads[i], NULL);
    CHECK(eer_run_on_stack(broken_chains, NULL, 1 << 20), "no thread");
    CHECK(eer_run_on_stack(unknown_addresses, NULL, 1 << 20), "no thread");
    CHECK(eer_trace_capture(trace, 64, eer_stack_low, eer_stack_high) == 0, "a thread that was not started here");
    return failures != 0;
}
