/* The stacks of threads, and what happens when one is full.
 *
 * Signal handlers should be installed with SA_ONSTACK. Otherwise a signal that arrives while a stack is
 * nearly full is lost, and the thread gets a StackOverflowError instead. */
#ifndef EER_STACK_H
#define EER_STACK_H

#include "eer_rt.h"
#ifdef _WIN32
#include "windows.h"
#else
#include <pthread.h>
#endif

/* The bounds of this thread's stack. They are NULL in threads that were not started here. */
extern _Thread_local char *eer_stack_low, *eer_stack_high;

/* Runs `run(arg)` on a new thread with a stack of `size` bytes and waits for it. Returns false if the
 * thread could not be made. Programs begin with this, because it also prepares for bad memory accesses. */
bool eer_run_on_stack(void (*run)(void *), void *arg, size_t size);

/* Starts such a thread and does not wait for it. Give the handle to
 * pthread_join or pthread_detach, or on Windows to CloseHandle. */
#ifdef _WIN32
typedef HANDLE EerThreadHandle;
#else
typedef pthread_t EerThreadHandle;
#endif
bool eer_start_on_stack(EerThreadHandle *thread, void (*run)(void *), void *arg, size_t size);

/* Throws a StackOverflowError now if less than 64 KB of the stack are left. Call this before taking a
 * lock or changing shared data, because an exception in the middle of that would do harm. */
void eer_stack_probe(void);

/* Provided by the rest of the runtime: throws a StackOverflowError. It is called on the stack that
 * overflowed, with 256 KB of space, and outside of the signal handler. */
EER_NORETURN void eer_throw_stack_overflow(void);

#endif
