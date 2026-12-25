/* Throwing exceptions, and what happens to those that nobody catches. */

_Thread_local EerTry *eer_tries;

/* Saving and restoring registers takes a few instructions here. The functions of the C library
 * are slower, and hide some of the registers from the garbage collector. */
#if defined(__x86_64__) && !defined(_WIN32)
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
    if (!t) {
        fflush(stdout);
        /* The text of an exception can fail to appear, too. */
        static _Thread_local bool is_ending;
        if (!is_ending) {
            is_ending = true;
            eer_uncaught(exception);
        }
        eer_System_exit(1);
    }
    eer_tries = t->next;
    t->exception = exception;
    eer_restore_registers(t->registers);
}

void eer_System_exit(i32 code) {
    fflush(stdout);
    exit(code);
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

void eer_throw_cast(const void *object, const char *to) {
    eer_fail_cast(eer_string_from(EER_TYPE(object)->name), eer_string_from(to));
}

void eer_assert_failed(const char *text, const EerString *message) {
    eer_fail_assertion(message ? (EerString *) message : eer_string_from(text));
}
