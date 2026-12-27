/* The Eer runtime, compiled as one file so that the parts can be inlined into each other. */

#define _GNU_SOURCE
#include "internal.h"
#include <unistd.h>
#include <errno.h>
#include <fcntl.h>
#include <limits.h>
#include <signal.h>
#include <sys/socket.h>
#include "memory.c"
#include "number.c"
#include "bigint.c"
#include "matrix.c"
#include "string.c"
#include "trace.c"
#include "stack.c"
#include "unicode.c"
#include "format.c"
#include "fdlibm.c"
#include "debug.c"
#include "throw.c"
#include "files.c"
#include "hardware.c"
#include "threads.c"
#include "web.c"
#include "sockets.c"

/* ----- objects and arrays ----- */

EerString *eer_Object_className(const void *o) { return eer_string_from(EER_TYPE(o)->name); }
EerString *eer_Object_packageName(const void *o) { return eer_string_from(EER_TYPE(o)->package); }

void *eer_make_array(const EerType *type, i32 length) {
    if (EER_UNLIKELY(length < 0)) eer_fail_size(length);
    return eer_new_array(type, length);
}

void *eer_make_arrays(const EerType *const *types, const i32 *lengths, i32 n) {
    void *array = eer_make_array(types[0], lengths[0]);
    if (n > 1) {
        if (lengths[1] < 0) eer_fail_size(lengths[1]);
        for (i32 i = 0; i < lengths[0]; i++) {
            void *inner = eer_make_arrays(types + 1, lengths + 1, n - 1);
            EER_AT(ref, array, i) = inner;
        }
    }
    return array;
}

void eer_Array_copy(void *from, i32 at, void *to, i32 to_at, i32 count) {
    const EerType *a = EER_TYPE(from), *b = EER_TYPE(to);
    size_t size = a->elem_size;
    bool both_objects = a->kind == EER_KIND_REF_ARRAY && b->kind == EER_KIND_REF_ARRAY;
    if (EER_UNLIKELY(!size || (a != b && !both_objects))) eer_fail_copy_type(from, to);
    if (EER_UNLIKELY((at | to_at | count) < 0 || (i64) at + count > EER_LENGTH(from)
            || (i64) to_at + count > EER_LENGTH(to))) {
        eer_fail_copy(from, at, EER_LENGTH(from), to, to_at, EER_LENGTH(to), count);
    }
    if (EER_UNLIKELY(a != b && b->elem_test)) {
        for (i32 i = 0; i < count; i++) {
            void *object = EER_AT(ref, from, at + i);
            eer_check_store(to, object);
            EER_AT(ref, to, to_at + i) = object;
        }
        return;
    }
    memmove((char *) EER_DATA(to) + (size_t) to_at * size,
        (const char *) EER_DATA(from) + (size_t) at * size, (size_t) count * size);
    if (EER_UNLIKELY(a->share != NULL)) a->share((char *) EER_DATA(to) + (size_t) to_at * size, count);
}

/* ----- start ----- */

/* Only what a program really uses takes up memory. */
#define MAIN_STACK ((size_t) 256 << 20)

void *eer_program_args(const EerType *type, i32 count, char **args) {
    /* The first one is the name of the program. */
    i32 n = count > 0 ? count - 1 : 0;
    void *array = eer_new_array(type, n);
    for (i32 i = 0; i < n; i++) EER_AT(ref, array, i) = eer_string_from(args[i + 1]);
    return array;
}

typedef struct Program {
    i32 count;
    char **args;
    i32 code;
} Program;

static __attribute__((noinline)) void run_program(void *p) {
    Program *program = p;
    eer_gc_register_thread(__builtin_frame_address(0));
    program->code = eer_start(program->count, program->args);
    eer_wait_for_threads();
}

int main(int count, char **args) {
    static char buffer[1 << 16];
    /* On a terminal every line shows at once; otherwise text is written in larger pieces. */
    setvbuf(stdout, buffer, isatty(1) ? _IOLBF : _IOFBF, sizeof buffer);
    eer_gc_init();
#ifdef EER_DEBUG
    start_debugger();
#endif
    Program program = {count, args};
    if (!eer_run_on_stack(run_program, &program, MAIN_STACK)) run_program(&program);
    fflush(stdout);
#ifdef EER_DEBUG
    debug_exit(program.code);
#endif
    _exit(program.code); /* threads may still run, and use what `exit` would clean up */
}
