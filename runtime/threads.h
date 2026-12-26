/* Threads and locks, as compiled programs use them. See threads.c. */

#pragma once
#include "eer_rt.h"

/* ----- locks ----- */

/* Any address can be a lock. `ns` is how long to wait at most, or below 0 for any time. Returns 1 when
 * this thread has the lock, 0 when it is too late, and -1 after an interrupt. */
i32 eer_monitor_enter(const void *key, i64 ns, bool can_interrupt);
bool eer_monitor_exit(const void *key);
i32 eer_monitor_count(const void *key);
bool eer_monitor_is_locked(const void *key);
i32 eer_monitor_wait(const void *key, const void *condition, i64 ns, bool can_interrupt);
bool eer_monitor_notify(const void *key, const void *condition, bool all);
void *eer_monitor_of_class(const EerString *name);

/* ----- static fields that are set on first use ----- */

typedef struct EerClassState {
    _Atomic bool is_ready;
    void *_Atomic owner; /* the thread that sets them */
} EerClassState;

EER_INLINE bool eer_class_ready(EerClassState *state) {
    return atomic_load_explicit(&state->is_ready, memory_order_acquire);
}
bool eer_class_begin(EerClassState *state);
void eer_class_end(EerClassState *state);

/* ----- class Thread ----- */

i64 eer_Thread_begin(void *thread, bool is_daemon, i64 stack);
void *eer_Thread_running(void);
i64 eer_Thread_adopt(void *thread);
void eer_Thread_signal(void *thread, i64 number);
void eer_Thread_permit(void *thread, i64 number);
bool eer_Thread_isMarked(void *thread, i64 number);
bool eer_Thread_interrupted(void);
bool eer_Thread_pause(i64 ns);
void eer_Thread_park(i64 ns);
void eer_Thread_yield(void);
void eer_wait_for_threads(void);

/* ----- fields that are `volatile` ----- */

/* All threads see these reads and writes in the same order. */
#define EER_VOLATILE_GET(place) __extension__({ \
        __typeof__((void) 0, (place)) v_; \
        __atomic_load(&(place), &v_, __ATOMIC_SEQ_CST); \
        v_; \
    })
#define EER_VOLATILE_SET(place, value) __extension__({ \
        __typeof__((void) 0, (place)) v_ = (value); \
        __atomic_store(&(place), &v_, __ATOMIC_SEQ_CST); \
    })
