/* The garbage collector, as compiled programs see it: how types are described, and how objects are
 * made. The rest, including how it all works, is in memory.c. */
#ifndef EER_MEMORY_H
#define EER_MEMORY_H

#include "eer_rt.h"
#include <stdatomic.h>

/* ----- making objects ----- */

/* Each thread takes cells of one size from its own stretch of free memory, which is already zero. */
typedef struct EerBump {
    uintptr_t next, limit;
} EerBump;

#define EER_INLINE_MAX 128 /* up to here there are cells of every multiple of 8 bytes */
#define EER_CLASSES 36

#ifndef EER_TLS /* the fastest kind of thread-local variable, which only works in executables */
#define EER_TLS __attribute__((tls_model("local-exec")))
#endif
extern __thread EerBump eer_bump[2][EER_CLASSES] EER_TLS;

/* Objects without references get cells of their own, which the collector never has to read. The C
 * compiler can work this out in advance if the type is `static const` in the same file. */
EER_INLINE bool eer_is_leaf(const EerType *type) {
    return type->ref_count == 0 && type->kind <= EER_KIND_ARRAY;
}

void *eer_new_slow(const EerType *type, size_t size);

/* A thread that gets a new object from another one without a lock has to see at least what kind of
 * object it is. x86 keeps writes in order by itself. */
#if defined(__x86_64__) || defined(__i386__)
#define EER_PUBLISH() atomic_signal_fence(memory_order_release)
#else
#define EER_PUBLISH() atomic_thread_fence(memory_order_release)
#endif

/* Makes an object of `size` bytes. Everything after the type is zero.
 *
 * Another thread's collection can stop this one between any two instructions. So `next` must move
 * before the object is written to, since the collector ignores whatever lies beyond `next`. And from
 * then on there must be a pointer to the object: without the `asm`, the C compiler might only keep
 * `end`, which looks like a pointer to the next object. */
EER_INLINE void *eer_new(const EerType *type, size_t size) {
    if (EER_LIKELY(size <= EER_INLINE_MAX)) {
        size_t cell = size <= 16 ? 16 : (size + 7) & ~(size_t) 7;
        EerBump *bump = &eer_bump[eer_is_leaf(type)][cell / 8];
        uintptr_t p = bump->next, end = p + cell;
        if (EER_LIKELY(end <= bump->limit)) {
            __asm__ volatile("" : "+r"(p) : : "memory");
            bump->next = end;
            atomic_signal_fence(memory_order_release);
            *(const EerType **) p = type;
            EER_PUBLISH();
            return (void *) p;
        }
    }
    return eer_new_slow(type, size);
}

/* Makes an array; `length` must not be negative. It gets a spare byte at the end, so that a pointer
 * just past the last element, which loops often leave behind, still keeps the array alive. */
EER_INLINE void *eer_new_array(const EerType *type, i64 length) {
    size_t bytes;
    if (EER_UNLIKELY(__builtin_mul_overflow((size_t) length, type->elem_size, &bytes) || bytes >> 48)) {
        bytes = (size_t) 1 << 48; /* fails for lack of memory */
    }
    EerArray *a = eer_new(type, sizeof(EerArray) + bytes + 1);
    a->length = length;
    EER_PUBLISH(); /* the collector needs the length to see the elements */
    return a;
}

/* The same for `new int[length]`, where the length comes from the program. */
EER_NORETURN void eer_fail_size(i32 length);
EER_INLINE void *eer_make_array(const EerType *type, i32 length) {
    if (EER_UNLIKELY(length < 0)) eer_fail_size(length);
    return eer_new_array(type, length);
}

/* Keeps an object alive up to this point, even if the C compiler only has a pointer to somewhere
 * outside it left, as can happen in loops over `a[i - k]`. */
#define EER_KEEP_ALIVE(p) __asm__ volatile("" : : "g"(p))

/* ----- the collector ----- */

/* Call this first, and then `eer_gc_register_thread` in every thread, before it touches an object.
 * `stack_top` is `__builtin_frame_address(0)` of a function that does not hold references itself, but
 * only calls the ones that do. Whoever starts a thread must keep what it passes on reachable until
 * the thread is registered. A thread must be unregistered before it ends.
 *
 * To stop a thread, the collector sends it a signal, SIGPWR. So system calls that wait, such as
 * `nanosleep`, may end early with EINTR. A thread must not block this signal, except while it handles
 * other signals: all handlers have to block it, and must not touch objects. */
void eer_gc_init(void);
void eer_gc_register_thread(void *stack_top);
void eer_gc_unregister_thread(void);

/* Tells the collector where else to look for references: global variables, for example. */
void eer_gc_add_roots(void *start, void *end);
/* The same for thread-local variables of this thread, until it is unregistered. */
void eer_gc_add_thread_roots(void *start, void *end);

void eer_gc_collect(void);

typedef struct EerGcStats {
    u64 heap_bytes;  /* in use by objects or set aside for them */
    u64 live_bytes;  /* found by the last collection */
    u64 collections;
    u64 pause_ns, max_pause_ns;
} EerGcStats;
extern EerGcStats eer_gc_stats;

/* ----- provided by the rest of the runtime ----- */

/* Must not return. */
EER_NORETURN void eer_throw_out_of_memory(void);

/* Throws a StackOverflowError at once if less than 64 KB of the stack are left. Everything here that
 * takes a lock calls this first, because an exception in the middle of that would do harm. */
void eer_stack_probe(void);

#endif
