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

void eer_throw_null(const char *message) { fail("NullPointerException", eer_string_from(message)); }

void eer_throw_index(const void *array, i32 index, const char *what) {
    char text[200];
    if (!array) {
        snprintf(text, sizeof text, "%s is null", what);
        eer_throw_null(text);
    }
    snprintf(text, sizeof text, "Index %d out of bounds for length %d", index, EER_LENGTH(array));
    fail("ArrayIndexOutOfBoundsException", eer_string_from(text));
}

void eer_throw_string_index(i32 index, i32 length) {
    char text[100];
    snprintf(text, sizeof text, "Index %d out of bounds for length %d", index, length);
    fail("StringIndexOutOfBoundsException", eer_string_from(text));
}

void eer_throw_cast(const void *object, const char *to) {
    char text[400];
    snprintf(text, sizeof text, "a %s is not a %s", EER_TYPE(object)->name, to);
    fail("ClassCastException", eer_string_from(text));
}

static EER_NORETURN void throw_negative_size(i32 length) {
    char text[20];
    snprintf(text, sizeof text, "%d", length);
    fail("NegativeArraySizeException", eer_string_from(text));
}

void eer_assert_failed(const char *text, const EerString *message) {
    fail("AssertionError", message ? message : eer_string_from(text));
}

/* ----- objects and arrays ----- */

EerString *eer_Object_className(const void *o) { return eer_string_from(EER_TYPE(o)->name); }

void *eer_make_array(const EerType *type, i32 length) {
    if (EER_UNLIKELY(length < 0)) throw_negative_size(length);
    return eer_new_array(type, length);
}

void *eer_make_arrays(const EerType *const *types, const i32 *lengths, i32 n) {
    void *array = eer_make_array(types[0], lengths[0]);
    if (n > 1) {
        if (lengths[1] < 0) throw_negative_size(lengths[1]);
        for (i32 i = 0; i < lengths[0]; i++) {
            void *inner = eer_make_arrays(types + 1, lengths + 1, n - 1);
            EER_AT(ref, array, i) = inner;
        }
    }
    return array;
}

void eer_Array_copy(const void *from, i32 at, void *to, i32 to_at, i32 count) {
    size_t size = EER_TYPE(from)->elem_size;
    memmove((char *) EER_DATA(to) + (size_t) to_at * size,
        (const char *) EER_DATA(from) + (size_t) at * size, (size_t) count * size);
}

/* ----- start ----- */

void *eer_program_args(const EerType *type, i32 count, char **args) {
    /* The first one is the name of the program. */
    i32 n = count > 0 ? count - 1 : 0;
    void *array = eer_new_array(type, n);
    for (i32 i = 0; i < n; i++) EER_AT(ref, array, i) = eer_string_from(args[i + 1]);
    return array;
}

int main(int count, char **args) {
    static char buffer[1 << 16];
    /* On a terminal every line shows at once; otherwise text is written in larger pieces. */
    setvbuf(stdout, buffer, isatty(1) ? _IOLBF : _IOFBF, sizeof buffer);
    i32 code = eer_start(count, args);
    fflush(stdout);
    return code;
}
