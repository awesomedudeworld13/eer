/* Throwing exceptions, and what happens to those that nobody catches. */

#include "stack.h"
#include "trace.h"

_Thread_local EerTry *eer_tries;

/* Saving and restoring registers takes a few instructions here. The functions of the C library
 * are slower, and hide some of the registers from the garbage collector. */
#if defined(__x86_64__) && defined(_WIN32)
__asm__(
    ".text\n"
    ".globl eer_save_registers\n"
    "eer_save_registers:\n"
    "    movq %rbx, 0(%rcx)\n"
    "    movq %rbp, 8(%rcx)\n"
    "    movq %r12, 16(%rcx)\n"
    "    movq %r13, 24(%rcx)\n"
    "    movq %r14, 32(%rcx)\n"
    "    movq %r15, 40(%rcx)\n"
    "    leaq 8(%rsp), %rdx\n"
    "    movq %rdx, 48(%rcx)\n"
    "    movq (%rsp), %rdx\n"
    "    movq %rdx, 56(%rcx)\n"
    "    movq %rsi, 64(%rcx)\n"
    "    movq %rdi, 72(%rcx)\n"
    "    movups %xmm6, 80(%rcx)\n"
    "    movups %xmm7, 96(%rcx)\n"
    "    movups %xmm8, 112(%rcx)\n"
    "    movups %xmm9, 128(%rcx)\n"
    "    movups %xmm10, 144(%rcx)\n"
    "    movups %xmm11, 160(%rcx)\n"
    "    movups %xmm12, 176(%rcx)\n"
    "    movups %xmm13, 192(%rcx)\n"
    "    movups %xmm14, 208(%rcx)\n"
    "    movups %xmm15, 224(%rcx)\n"
    "    xorl %eax, %eax\n"
    "    ret\n"
    /* The same as below, but calls the function in %rdx once the stack is that of the `try`. */
    ".globl eer_restore_registers_after\n"
    "eer_restore_registers_after:\n"
    "    movq %rcx, %rbx\n"
    "    movq 48(%rcx), %rsp\n"
    "    andq $-16, %rsp\n"
    "    subq $32, %rsp\n"
    "    call *%rdx\n"
    "    movq %rbx, %rcx\n"
    ".globl eer_restore_registers\n"
    "eer_restore_registers:\n"
    "    movq 0(%rcx), %rbx\n"
    "    movq 8(%rcx), %rbp\n"
    "    movq 16(%rcx), %r12\n"
    "    movq 24(%rcx), %r13\n"
    "    movq 32(%rcx), %r14\n"
    "    movq 40(%rcx), %r15\n"
    "    movq 48(%rcx), %rsp\n"
    "    movq 64(%rcx), %rsi\n"
    "    movq 72(%rcx), %rdi\n"
    "    movups 80(%rcx), %xmm6\n"
    "    movups 96(%rcx), %xmm7\n"
    "    movups 112(%rcx), %xmm8\n"
    "    movups 128(%rcx), %xmm9\n"
    "    movups 144(%rcx), %xmm10\n"
    "    movups 160(%rcx), %xmm11\n"
    "    movups 176(%rcx), %xmm12\n"
    "    movups 192(%rcx), %xmm13\n"
    "    movups 208(%rcx), %xmm14\n"
    "    movups 224(%rcx), %xmm15\n"
    "    movl $1, %eax\n"
    "    jmpq *56(%rcx)\n");
EER_NORETURN void eer_restore_registers_after(EerRegisters registers, void (*f)(void));
#elif defined(__x86_64__)
__asm__(
    ".text\n"
    ".globl " EER_SYMBOL "eer_save_registers\n"
    EER_SYMBOL "eer_save_registers:\n"
    "    movq %rbx, 0(%rdi)\n"
    "    movq %rbp, 8(%rdi)\n"
    "    movq %r12, 16(%rdi)\n"
    "    movq %r13, 24(%rdi)\n"
    "    movq %r14, 32(%rdi)\n"
    "    movq %r15, 40(%rdi)\n"
    "    leaq 8(%rsp), %rdx\n"
    "    movq %rdx, 48(%rdi)\n"
    "    movq (%rsp), %rdx\n"
    "    movq %rdx, 56(%rdi)\n"
    "    xorl %eax, %eax\n"
    "    ret\n"
    ".globl " EER_SYMBOL "eer_restore_registers\n"
    EER_SYMBOL "eer_restore_registers:\n"
    "    movq 0(%rdi), %rbx\n"
    "    movq 8(%rdi), %rbp\n"
    "    movq 16(%rdi), %r12\n"
    "    movq 24(%rdi), %r13\n"
    "    movq 32(%rdi), %r14\n"
    "    movq 40(%rdi), %r15\n"
    "    movq 48(%rdi), %rsp\n"
    "    movl $1, %eax\n"
    "    jmpq *56(%rdi)\n");
#elif defined(__aarch64__)
__asm__(
    ".text\n"
    ".balign 4\n"
    ".globl " EER_SYMBOL "eer_save_registers\n"
    EER_SYMBOL "eer_save_registers:\n"
    "    stp x19, x20, [x0]\n"
    "    stp x21, x22, [x0, #16]\n"
    "    stp x23, x24, [x0, #32]\n"
    "    stp x25, x26, [x0, #48]\n"
    "    stp x27, x28, [x0, #64]\n"
    "    stp x29, x30, [x0, #80]\n"
    "    mov x2, sp\n"
    "    str x2, [x0, #96]\n"
    "    stp d8, d9, [x0, #104]\n"
    "    stp d10, d11, [x0, #120]\n"
    "    stp d12, d13, [x0, #136]\n"
    "    stp d14, d15, [x0, #152]\n"
    "    mov w0, #0\n"
    "    ret\n"
    ".globl " EER_SYMBOL "eer_restore_registers\n"
    EER_SYMBOL "eer_restore_registers:\n"
    "    ldp x19, x20, [x0]\n"
    "    ldp x21, x22, [x0, #16]\n"
    "    ldp x23, x24, [x0, #32]\n"
    "    ldp x25, x26, [x0, #48]\n"
    "    ldp x27, x28, [x0, #64]\n"
    "    ldp x29, x30, [x0, #80]\n"
    "    ldr x2, [x0, #96]\n"
    "    mov sp, x2\n"
    "    ldp d8, d9, [x0, #104]\n"
    "    ldp d10, d11, [x0, #120]\n"
    "    ldp d12, d13, [x0, #136]\n"
    "    ldp d14, d15, [x0, #152]\n"
    "    mov w0, #1\n"
    "    ret\n");
#endif

void eer_throw(void *exception) {
    EerTry *t = eer_tries;
#ifdef EER_DEBUG
    debug_throw(exception, t != NULL);
#endif
    if (!t) {
        fflush(stdout);
        /* The text of an exception can fail to appear, too. */
        static _Thread_local bool is_ending;
        if (!is_ending) {
            is_ending = true;
            eer_uncaught(exception);
            eer_wait_for_threads();
        }
        eer_System_exit(1);
    }
    eer_tries = t->next;
    t->exception = exception;
#ifdef EER_DEBUG
    /* Code of the library may hold a lock here, so it only waits if functions of the program end. */
    if (eer_debug_mode && eer_frames != t->frames) eer_debug_wait();
    eer_frames = t->frames;
#endif
#ifdef _WIN32
    /* An exception that is caught within the reserve leaves the stack full. */
    if (is_full && (char *) t - eer_stack_low > (ptrdiff_t) (STACK_EXTRA + STACK_PROBE)) eer_restore_registers_after(t->registers, after_overflow);
#endif
    eer_restore_registers(t->registers);
}

void eer_System_exit(i32 code) {
    fflush(stdout);
#ifdef EER_DEBUG
    debug_exit(code);
#endif
    _exit(code); /* other threads may still run, and use what `exit` would clean up */
}

/* ----- failures that the runtime and compiled programs notice ----- */

void eer_throw_null(const char *message) { eer_fail_null(eer_string_from(message)); }

void eer_throw_index(const void *array, i32 index, const char *what) {
    if (!array) {
        char text[200];
        snprintf(text, sizeof text, "%s is null", what);
        eer_throw_null(text);
    }
    eer_fail_index(index, EER_LENGTH(array));
}

void eer_throw_index_of(i32 index, i32 length) { eer_fail_index(index, length); }

void eer_throw_cast(const void *object, const char *to) {
    eer_fail_cast(eer_string_from(EER_TYPE(object)->name), eer_string_from(to));
}

void eer_throw_store(const void *object) { eer_fail_store((void *) object); }

void eer_assert_failed(const char *text, const EerString *message) {
    eer_fail_assertion(message ? (EerString *) message : eer_string_from(text));
}

void eer_throw_stack_overflow(void) { eer_fail_stack(); }
void eer_throw_out_of_memory(void) { eer_fail_memory(); }

/* ----- stack traces ----- */

#define MAX_CALLS 1024

void *eer_Trace_calls(void *like) {
    eer_stack_probe();
    void *calls[MAX_CALLS];
    i32 n = eer_trace_capture(calls, MAX_CALLS, eer_stack_low, eer_stack_high);
    void *array = eer_new_array(EER_TYPE(like), n);
    memcpy(EER_DATA(array), calls, (size_t) n * sizeof *calls);
    return array;
}

/* Finds the entry of a function in `eer_function_names`: a sign and its name, up to the line break. */
static const char *function_entry(const char *function) {
    char start[16] = "\n";
    size_t n = 1;
    if (!function || *function++ != 'f') return NULL;
    while (*function >= '0' && *function <= '9' && n < sizeof start - 1) start[n++] = *function++;
    if (n == 1 || *function != '_') return NULL;
    for (const char *at = eer_function_names; *at; at = strchr(at, '\n') + 1) {
        if (strncmp(at, start + 1, n - 1) == 0 && (at[n - 1] < '0' || at[n - 1] > '9')) return at + n - 1;
    }
    return NULL;
}

/* Leaves out what does not help: how the exception was made, and what happens inside of the library.
 * The signs in `eer_function_names` say what is what:
 *   ' ' a function of the program
 *   '+' one of the library, only shown if the program called it
 *   '!' makes an exception
 *   '~' sets the fields of a new object, and is a part of the constructor that calls it */
typedef struct TraceText {
    char *text;            /* NULL if there is no memory for it */
    size_t size, room;
    bool is_inside;        /* there was a call that is not a part of making the exception */
    const char *part;      /* the entry of a function whose caller is the same function */
    const char *library;   /* the last call inside of the library, which may be shown */
    EerPlace library_place;
} TraceText;

static void describe_call(TraceText *t, const char *entry, EerPlace place) {
    i32 length = (i32) (strchr(entry, '\n') - entry) - 1;
    const char *directory = place.directory ? place.directory : "", *slash = place.directory ? "/" : "";
    size_t most = (size_t) length + strlen(directory) + strlen(place.file) + 20;
    if (t->room - t->size < most) {
        size_t room = 2 * t->room + most;
        char *text = realloc(t->text, room);
        if (!text) return;
        t->text = text;
        t->room = room;
    }
    t->size += (size_t) snprintf(t->text + t->size, most, "%.*s\t%s%s%s\t%d\n", length, entry + 1, directory, slash, place.file, place.line);
}

static void describe_place(TraceText *t, EerPlace place) {
    const char *end = strrchr(place.file, '.');
    if (end && (strcmp(end, ".c") == 0 || strcmp(end, ".h") == 0)) return;
    const char *entry = function_entry(place.function);
    if (!entry) { /* one of those that report failures */
        t->is_inside = true;
        return;
    }
    if (*entry == '!' && !t->is_inside) return;
    t->is_inside = true;
    if (t->part) {
        size_t length = (size_t) (strchr(entry, '\n') - entry);
        bool is_same = strncmp(t->part + 1, entry + 1, length) == 0;
        t->part = NULL;
        if (is_same) return;
    }
    if (*entry == '~') t->part = entry;
    if (*entry == '+') {
        t->library = entry;
        t->library_place = place;
        t->library_place.line = 0; /* means nothing to users */
        return;
    }
    if (t->library) describe_call(t, t->library, t->library_place);
    t->library = NULL;
    describe_call(t, entry, place);
}

EerString *eer_Trace_describe(void *calls) {
    eer_stack_probe();
    void *const *all = EER_DATA(calls);
    i32 n = EER_LENGTH(calls), different = 0;
    /* In a recursion, the same few addresses return again and again. */
    void *addresses[MAX_CALLS];
    i32 which[MAX_CALLS];
    for (i32 i = 0; i < n; i++) {
        i32 k = 0;
        while (k < different && addresses[k] != all[i]) k++;
        if (k == different) addresses[different++] = all[i];
        which[i] = k;
    }
    EerPlaces *places = malloc((size_t) different * sizeof *places + 1);
    TraceText t = {0};
    if (places) {
        eer_trace_find(addresses, different, places);
        for (i32 i = 0, shown = 0; i < n && shown < MAX_CALLS; i++) {
            for (const EerPlace *p = places[which[i]]; p->file; p++, shown++) describe_place(&t, *p);
        }
    }
    free(places);
    EerString *result = eer_string_of(t.text ? t.text : "", (i32) t.size);
    free(t.text);
    return result;
}
