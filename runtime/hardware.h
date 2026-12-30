/* Small functions of the classes Memory, Atomic and Cpu. They become single instructions. */

#pragma once
#include "eer_rt.h"

/* ----- class Memory ----- */

void *eer_Memory_allocate(i64 size);
void *eer_Memory_resize(void *p, i64 size);
void eer_Memory_free(void *p);
EerString *eer_Memory_text(i8 *chars);
i8 *eer_Memory_chars(EerString *text);
static inline void eer_Memory_copy(void *to, void *from, i64 size) { __builtin_memmove(to, from, (size_t) size); }
static inline void eer_Memory_fill(void *to, i32 value, i64 size) { __builtin_memset(to, value, (size_t) size); }
static inline i32 eer_Memory_compare(void *a, void *b, i64 size) { return __builtin_memcmp(a, b, (size_t) size); }

/* ----- class Atomic ----- */

#define ATOMICS(name, type) \
    static inline type eer_atomic_load_##name(type *p) { return __atomic_load_n(p, __ATOMIC_SEQ_CST); } \
    static inline void eer_atomic_store_##name(type *p, type v) { __atomic_store_n(p, v, __ATOMIC_SEQ_CST); } \
    static inline type eer_atomic_swap_##name(type *p, type v) { return __atomic_exchange_n(p, v, __ATOMIC_SEQ_CST); } \
    static inline type eer_atomic_add_##name(type *p, type v) { return __atomic_fetch_add(p, v, __ATOMIC_SEQ_CST); } \
    static inline type eer_atomic_and_##name(type *p, type v) { return __atomic_fetch_and(p, v, __ATOMIC_SEQ_CST); } \
    static inline type eer_atomic_or_##name(type *p, type v) { return __atomic_fetch_or(p, v, __ATOMIC_SEQ_CST); } \
    static inline type eer_atomic_xor_##name(type *p, type v) { return __atomic_fetch_xor(p, v, __ATOMIC_SEQ_CST); } \
    static inline bool eer_atomic_cas_##name(type *p, type old, type v) { \
        return __atomic_compare_exchange_n(p, &old, v, false, __ATOMIC_SEQ_CST, __ATOMIC_SEQ_CST); \
    }

ATOMICS(int, i32)
ATOMICS(long, i64)

/* ----- class Cpu ----- */

static inline i64 eer_Cpu_cycles(void) {
#if defined __x86_64__
    return (i64) __builtin_ia32_rdtsc();
#elif defined __aarch64__
    i64 v;
    __asm__ volatile("mrs %0, cntvct_el0" : "=r"(v));
    return v;
#else
    return (i64) __builtin_readcyclecounter();
#endif
}

static inline void eer_Cpu_pause(void) {
#if defined __x86_64__
    __builtin_ia32_pause();
#elif defined __aarch64__
    __asm__ volatile("yield");
#endif
}

static inline void eer_Cpu_fence(void) { __atomic_thread_fence(__ATOMIC_SEQ_CST); }
/* What this thread wrote before can be seen by whoever sees what it writes after this. */
static inline void eer_publish(void) { __atomic_thread_fence(__ATOMIC_RELEASE); }
static inline void eer_Cpu_prefetch(void *p) { __builtin_prefetch(p); }
i32 eer_Cpu_pageSize(void);
i32 eer_Cpu_count(void);
