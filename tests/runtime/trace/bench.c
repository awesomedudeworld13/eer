/* What everything costs. Other programs may be running, so this shows the best of several rounds. */
#include "check.h"

#define BEST_OF(rounds, times, action)                           \
    ({                                                           \
        f64 best = 1e9;                                          \
        for (volatile i32 round = 0; round < (rounds); round++) { \
            f64 start = now();                                   \
            for (volatile i32 i = 0; i < (times); i++) action;   \
            f64 took = (now() - start) / (times);                \
            if (took < best) best = took;                        \
        }                                                        \
        best;                                                    \
    })

static __thread jmp_buf caught;
static void *trace[2000];
static i32 length;
static volatile int nothing;

EER_NORETURN void eer_throw_stack_overflow(void) {
    length = eer_trace_capture(trace, 1024, eer_stack_low, eer_stack_high);
    longjmp(caught, 1);
}

static NOINLINE void at_depth(i32 depth, i32 frames) {
    if (depth > 0) {
        at_depth(depth - 1, frames);
        nothing++;
        return;
    }
    f64 best = BEST_OF(20, 100000, length = eer_trace_capture(trace, frames, eer_stack_low, eer_stack_high));
    printf("  eer_trace_capture, %d frames: %.0f ns\n", length, best * 1e9);
}

static NOINLINE int forever(int n) { return forever(n + 1) + nothing; }
static NOINLINE int large(int n) {
    volatile char data[60000];
    data[n] = 1;
    return large(n + 1) + data[nothing];
}

static void costs(void *p) {
    at_depth(60, 10);
    at_depth(60, 50);
    EerPlaces places[20];
    f64 start = now();
    eer_trace_find(trace, 20, places);
    f64 first = now() - start;
    f64 best = BEST_OF(20, 1, eer_trace_find(trace, 20, places));
    printf("  eer_trace_find, 20 frames: %.2f ms, then %.2f ms\n", first * 1e3, best * 1e3);
    best = BEST_OF(20, 100, if (setjmp(caught) == 0) large(0));
    printf("  catching an overflow, apart from the calls: %.1f us\n", best * 1e6);
}

static void overflow_once(void *p) { if (setjmp(caught) == 0) forever(0); }
static void nothing_to_do(void *p) {}

static void *plain(void *p) { return NULL; }
static void plain_thread(void) {
    pthread_t t;
    pthread_create(&t, NULL, plain, NULL);
    pthread_join(t, NULL);
}

int main(void) {
    eer_run_on_stack(costs, NULL, 1 << 20);
    printf("  eer_run_on_stack, 1 MB: %.0f us\n", BEST_OF(50, 50, eer_run_on_stack(nothing_to_do, NULL, 1 << 20)) * 1e6);
    printf("  eer_run_on_stack, 256 MB: %.0f us\n", BEST_OF(50, 50, eer_run_on_stack(nothing_to_do, NULL, 256 << 20)) * 1e6);
    printf("  pthread_create and pthread_join alone: %.0f us\n", BEST_OF(50, 50, plain_thread()) * 1e6);
    f64 best = BEST_OF(3, 1, eer_run_on_stack(overflow_once, NULL, 256 << 20));
    printf("  filling 256 MB with calls until the overflow: %.0f ms\n", best * 1e3);
    return 0;
}
