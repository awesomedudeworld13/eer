/* The Eer runtime, compiled as one file so that the parts can be inlined into each other. */

#define _GNU_SOURCE
#include "internal.h"
#include <unistd.h>
#include "memory.c"
#include "number.c"
#include "string.c"

/* ----- failures ----- */

EER_NORETURN static void fail(const char *kind, const EerString *message) {
    fflush(stdout);
    if (message) fprintf(stderr, "%s: %s\n", kind, (const char *) message->data);
    else fprintf(stderr, "%s\n", kind);
    exit(1);
}

void eer_throw_div_zero(void) { fail("ArithmeticException", eer_string_from("/ by zero")); }

void eer_assert_failed(const char *text, const EerString *message) {
    fail("AssertionError", message ? message : eer_string_from(text));
}

/* ----- start ----- */

int main(void) {
    static char buffer[1 << 16];
    /* On a terminal every line shows at once; otherwise text is written in larger pieces. */
    setvbuf(stdout, buffer, isatty(1) ? _IOLBF : _IOFBF, sizeof buffer);
    i32 code = eer_start();
    fflush(stdout);
    return code;
}
