/* What the tests share. */
#ifndef CHECK_H
#define CHECK_H

#include "../../../runtime/stack.h"
#include "../../../runtime/trace.h"
#include <setjmp.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <time.h>

#define NOINLINE __attribute__((noinline))

/* clang merges equal calls on different lines into one unless the function has this attribute. */
#if __has_attribute(nomerge)
#define NOMERGE __attribute__((nomerge))
#else
#define NOMERGE
#endif

static _Atomic int failures;
#define CHECK(condition, ...)                                          \
    do {                                                               \
        if (!(condition)) {                                            \
            failures++;                                                \
            printf("  FAILED %s:%d: ", __FILE_NAME__, __LINE__);       \
            printf(__VA_ARGS__);                                       \
            printf("\n");                                              \
        }                                                              \
    } while (0)
#ifndef __FILE_NAME__
#define __FILE_NAME__ __FILE__
#endif

static f64 now(void) {
    struct timespec t;
    clock_gettime(CLOCK_MONOTONIC, &t);
    return (f64) t.tv_sec + (f64) t.tv_nsec * 1e-9;
}

/* Finds the places of a trace and compares them with a text such as "a.eer:12 b.eer:3 ". Lines in
 * stack.c are written as "stack.c", because they change when that file does. */
static void check_places(const char *what, void **trace, i32 n, const char *expected) {
    EerPlaces places[64];
    char text[4000] = "";
    size_t at = 0;
    eer_trace_find(trace, n, places);
    for (i32 i = 0; i < n; i++) {
        for (const EerPlace *place = places[i]; place == places[i] || place->file; place++) {
            const char *directory = place->directory ? place->directory : "";
            if (place->file && strcmp(place->file, "stack.c") == 0) {
                at += (size_t) snprintf(text + at, sizeof text - at, "stack.c ");
                continue;
            }
            at += (size_t) snprintf(text + at, sizeof text - at, "%s%s%s:%d ", directory, *directory ? "/" : "",
                place->file ? place->file : "?", place->line);
        }
    }
    CHECK(strcmp(text, expected) == 0, "%s\n    expected %s\n    found    %s", what, expected, text);
}

#endif
