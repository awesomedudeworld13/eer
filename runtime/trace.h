/* Traces: which calls led to a place in the program, and where they are in the source. */
#ifndef EER_TRACE_H
#define EER_TRACE_H

#include "eer_rt.h"

/* The systems on which traces, and exceptions for stack overflows, work. Elsewhere traces are empty. */
#if defined(__linux__) && defined(__LP64__) && (defined(__x86_64__) || defined(__AARCH64EL__))
#define EER_HAS_TRACES
#endif
#if defined(_WIN32) && defined(__x86_64__)
#define EER_HAS_TRACES
#endif

/* Stores the return addresses of the calling functions, innermost first, and returns how many.
 * `stack_low` and `stack_high` are the bounds of this thread's stack. */
i32 eer_trace_capture(void **out, i32 max, const void *stack_low, const void *stack_high);

/* The same, but starts with the function that has the given frame pointer. */
i32 eer_trace_follow(const void *frame, void **out, i32 max, const void *stack_low, const void *stack_high);

#ifdef _WIN32
/* The same, but starts with the registers in a CONTEXT, whose place comes first. */
i32 eer_trace_from(const void *context, void **out, i32 max, const void *stack_low, const void *stack_high);

/* If this is set, the next trace of the thread starts with these registers. */
extern _Thread_local const void *eer_trace_start;
#endif

typedef struct EerPlace {
    const char *file;      /* without its directory; NULL if the place is unknown */
    i32 line;
    const char *directory; /* only given if other files of the program have the same name */
    const char *function;  /* the C function that the place is in */
} EerPlace;

/* The C compiler may put the code of a function right where it is called. Then one return address
 * stands for several calls: the innermost comes first, and the last is followed by one without file. */
#define EER_PLACES 32
typedef EerPlace EerPlaces[EER_PLACES];

/* Finds the places of the calls that belong to return addresses. Signal handlers may use it. */
void eer_trace_find(void *const *addresses, i32 count, EerPlaces *out);

#endif
