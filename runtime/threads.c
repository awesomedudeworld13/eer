/* Threads, and the locks behind `synchronized`, `wait` and `notify`.
 *
 * A thread that has to wait always sleeps on its own `signal`. Whoever changes what it waits for
 * raises that number and wakes it up. The thread reads the number before it looks at what it waits
 * for, so nothing that happens in between gets lost.
 *
 * Any object can be a lock, but few ever are. So objects have no room for one. Instead there is a table
 * in which the address of an object, which never moves, leads to a bucket. Mostly nobody has to wait.
 * Then a single number in the bucket is enough: the address of the object together with who has locked
 * it, and how often. Only when a thread has to wait, or two objects need the same bucket, does it get
 * `Monitor`s with lists. It keeps those until nobody needs any of them. */

#include "stack.h"
#include <errno.h>
#include <limits.h>
#include <time.h>
#ifndef _WIN32
#include <linux/futex.h>
#include <sched.h>
#include <sys/syscall.h>
#endif

typedef struct Peer {
    _Atomic u32 signal;
    _Atomic bool is_interrupted;
    _Atomic bool has_permit;    /* for `unpark` */
    u32 held;                   /* the number of locks it has */
    u32 index;                  /* its place in `peers`, or 0 if there was none left */
    const void *_Atomic object; /* the `Thread`, as long as it runs */
    struct Peer *next;          /* the next unused one */
} Peer;

typedef struct Waiter {
    Peer *peer;
    const void *condition;
    struct Waiter *next;
    bool is_notified;
    bool is_called;       /* it has been woken up, but has not looked yet */
} Waiter;

typedef struct Monitor {
    const void *key;
    Peer *owner;
    u32 count;            /* how many times the owner has entered */
    u32 users;            /* the owner, and all that wait here */
    Waiter *entering, *waiting;
    struct Monitor *next;
} Monitor;

typedef struct Bucket {
    /* 0 if nothing is locked, HAS_MONITORS, or from the upper to the lower bits: the address of the
     * object without its last 3 bits, which are 0, the index of the owner in 14 bits, how many more
     * times it has entered in 4 bits, and a 0 */
    _Alignas(64) _Atomic u64 word;
    _Atomic u32 lock; /* for everything else */
    Monitor *first, *unused;
} Bucket;

#define HAS_MONITORS ((u64) 1)
#define MAX_PEERS (1 << 14)
#define COUNT_ONE ((u64) 2)
#define COUNT_MASK ((u64) 0x1E)

#define BUCKETS 1024
static Bucket buckets[BUCKETS];

static Peer main_peer = {.index = 1};
static Peer *peers[MAX_PEERS] = {[1] = &main_peer};
static u32 peer_count = 2;
static bool has_threads; /* whether the program has ever started one */
static _Thread_local Peer *peer = &main_peer;
static _Thread_local void *current_thread;
static _Atomic u32 peers_lock;
static Peer *unused_peers;
static _Atomic u32 running; /* threads that the program waits for at the end */

/* ----- waiting ----- */

#define FOREVER INT64_MAX

#ifdef _WIN32
#define now_ns os_nanos
#else
static i64 now_ns(void) {
    struct timespec t;
    clock_gettime(CLOCK_MONOTONIC, &t);
    return t.tv_sec * 1000000000ll + t.tv_nsec;
}
#endif

static i64 deadline(i64 ns) {
    i64 end;
    return ns < 0 || __builtin_add_overflow(now_ns(), ns, &end) ? FOREVER : end;
}

/* Sleeps unless `*word` has another value by now. Can also return early for no reason. */
#ifdef _WIN32
static void sleep_on(_Atomic u32 *word, u32 value, i64 until) {
    DWORD ms = INFINITE;
    if (until != FOREVER) {
        /* Otherwise Windows looks at the clock only 64 times a second. */
        static _Atomic bool is_exact;
        if (!atomic_exchange(&is_exact, true)) timeBeginPeriod(1);
        i64 left = (until - now_ns() + 999999) / 1000000;
        if (left <= 0) return;
        ms = left < INT32_MAX ? (DWORD) left : INT32_MAX;
    }
    WaitOnAddress((void *) word, &value, sizeof value, ms);
}

static void wake_all(_Atomic u32 *word) { WakeByAddressAll((void *) word); }
#else
static void sleep_on(_Atomic u32 *word, u32 value, i64 until) {
    struct timespec t = {until / 1000000000, until % 1000000000};
    syscall(SYS_futex, word, FUTEX_WAIT_BITSET_PRIVATE, value, until == FOREVER ? NULL : &t, NULL, FUTEX_BITSET_MATCH_ANY);
}

static void wake_all(_Atomic u32 *word) { syscall(SYS_futex, word, FUTEX_WAKE_PRIVATE, INT_MAX, NULL, NULL, 0); }
#endif

static void wake(_Atomic u32 *word) {
    atomic_fetch_add(word, 1);
    wake_all(word);
}

static bool take_interrupt(void) {
    return atomic_load(&peer->is_interrupted) && atomic_exchange(&peer->is_interrupted, false);
}

/* ----- locks ----- */

static Bucket *bucket_of(const void *key) {
    uintptr_t h = (uintptr_t) key >> 3;
    return &buckets[(h ^ h >> 10 ^ h >> 20) % BUCKETS];
}

/* The number in the bucket of an object that this thread has locked once. */
static u64 own_word(const void *key) { return (u64) (uintptr_t) key << 16 | (u64) peer->index << 5; }
static bool is_own(u64 word, u64 own) { return (word & ~COUNT_MASK) == own; }

static Monitor *find_monitor(const Bucket *b, const void *key) {
    Monitor *m = b->first;
    while (m && m->key != key) m = m->next;
    return m;
}

static void append(Waiter **list, Waiter *w) {
    while (*list) list = &(*list)->next;
    *list = w;
}

static void drop(Waiter **list, const Waiter *w) {
    while (*list && *list != w) list = &(*list)->next;
    if (*list) *list = w->next;
}

/* The rest of these functions run while their bucket is locked. */

static void own(Monitor *m, u32 count) {
    m->owner = peer;
    m->count = count;
    peer->held++;
}

static void leave(Bucket *b, Monitor *m) {
    if (!m->owner && m->entering && !m->entering->is_called) {
        m->entering->is_called = true;
        wake(&m->entering->peer->signal);
    }
    if (--m->users) return;
    Monitor **link = &b->first;
    while (*link != m) link = &(*link)->next;
    *link = m->next;
    m->next = b->unused;
    b->unused = m;
    if (!b->first) atomic_store(&b->word, 0);
}

static Monitor *add_monitor(Bucket *b, const void *key) {
    Monitor *m = b->unused;
    if (m) b->unused = m->next;
    else if (!(m = malloc(sizeof *m))) {
        unlock(&b->lock);
        eer_throw_out_of_memory();
    }
    *m = (Monitor) {.key = key, .users = 1, .next = b->first};
    b->first = m;
    return m;
}

/* Makes sure that the bucket has monitors. If something is locked, its owner will notice. */
static void use_monitors(Bucket *b) {
    u64 word = atomic_load(&b->word);
    Monitor *m = NULL;
    while (word != HAS_MONITORS) {
        if (word && !m) m = add_monitor(b, NULL);
        if (!atomic_compare_exchange_weak(&b->word, &word, HAS_MONITORS)) continue;
        if (word) {
            m->key = (const void *) (uintptr_t) (word >> 19 << 3);
            m->owner = peers[word >> 5 & (MAX_PEERS - 1)];
            m->count = (u32) ((word & COUNT_MASK) / COUNT_ONE) + 1;
        } else if (m) {
            b->first = m->next;
            m->next = b->unused;
            b->unused = m;
        }
        return;
    }
}

/* Waits until nobody has the lock. Returns 1 when this thread has got it, 0 when it is too late,
 * and -1 after an interrupt. The caller counts as a user already. */
static i32 enter_slowly(Bucket *b, Monitor *m, u32 count, i64 until, bool can_interrupt) {
    Waiter w = {.peer = peer};
    bool is_listed = false;
    for (;;) {
        if (!m->owner) {
            if (is_listed) drop(&m->entering, &w);
            own(m, count);
            return 1;
        }
        i32 result = 2;
        if (can_interrupt && take_interrupt()) result = -1;
        else if (until != FOREVER && now_ns() >= until) result = 0;
        if (result != 2) {
            if (is_listed) drop(&m->entering, &w);
            return result;
        }
        if (!is_listed) {
            /* Most locks are free again very soon. */
            unlock(&b->lock);
            for (i32 i = 0; i < 100 && __atomic_load_n(&m->owner, __ATOMIC_RELAXED); i++) eer_Cpu_pause();
            lock(&b->lock);
            if (!m->owner) continue;
            append(&m->entering, &w);
            is_listed = true;
        }
        u32 signal = atomic_load(&peer->signal);
        unlock(&b->lock);
        sleep_on(&peer->signal, signal, until);
        lock(&b->lock);
        w.is_called = false;
    }
}

/* Replaces the number in a bucket, if it is still `from`. */
static bool replace_word(Bucket *b, u64 from, u64 to) {
    /* As long as the program has started no thread, this need not be atomic. That is much faster. */
    if (!has_threads) {
        atomic_store_explicit(&b->word, to, memory_order_relaxed);
        return true;
    }
    return atomic_compare_exchange_strong(&b->word, &from, to);
}

/* Tries to do with the number in the bucket. */
static bool enter_quickly(Bucket *b, u64 own, bool can_wait) {
    /* Most locks are free again very soon. */
    for (i32 tries = 0; tries < (can_wait ? 30 : 1); tries++) {
        u64 word = atomic_load_explicit(&b->word, memory_order_relaxed);
        if (word == 0) {
            if (replace_word(b, word, own)) {
                peer->held++;
                return true;
            }
        } else if (is_own(word, own)) {
            if ((word & COUNT_MASK) == COUNT_MASK) return false;
            return replace_word(b, word, word + COUNT_ONE);
        }
        if (word == HAS_MONITORS) return false;
        for (i32 i = 0; can_wait && i < 1 << (tries < 16 ? tries / 2 : 8); i++) eer_Cpu_pause();
    }
    return false;
}

/* `ns` is how long to wait at most, or below 0 for any time. */
i32 eer_monitor_enter(const void *key, i64 ns, bool can_interrupt) {
#ifdef EER_DEBUG
    if (is_asking && ns < 0) {
        /* The thread that has the lock may have to wait for the debugger. */
        if (eer_monitor_enter(key, 100000000, false) == 1) return 1;
        eer_fail_null(eer_string_from("the lock is busy"));
    }
#endif
    if (EER_UNLIKELY(!key)) eer_throw_null("cannot lock `null`");
    eer_stack_probe();
    Bucket *b = bucket_of(key);
    if (peer->index && enter_quickly(b, own_word(key), ns != 0)) return 1;
    lock(&b->lock);
    use_monitors(b);
    Monitor *m = find_monitor(b, key);
    i32 result = 1;
    if (!m) {
        m = add_monitor(b, key);
        own(m, 1);
    } else if (m->owner == peer) {
        m->count++;
    } else if (!m->owner) {
        m->users++;
        own(m, 1);
    } else if (ns == 0) {
        result = 0;
    } else {
        m->users++;
        result = enter_slowly(b, m, 1, deadline(ns), can_interrupt);
        if (result != 1) leave(b, m);
    }
    unlock(&b->lock);
    return result;
}

/* Returns false if this thread does not have the lock. */
bool eer_monitor_exit(const void *key) {
    Bucket *b = bucket_of(key);
    u64 own = own_word(key), word = atomic_load_explicit(&b->word, memory_order_relaxed);
    if (is_own(word, own)) {
        bool is_last = word == own;
        if (replace_word(b, word, is_last ? 0 : word - COUNT_ONE)) {
            peer->held -= is_last;
            return true;
        }
    }
    lock(&b->lock);
    Monitor *m = find_monitor(b, key);
    bool is_owner = m && m->owner == peer;
    if (is_owner && --m->count == 0) {
        m->owner = NULL;
        peer->held--;
        leave(b, m);
    }
    unlock(&b->lock);
    return is_owner;
}

/* How many times this thread has entered. */
i32 eer_monitor_count(const void *key) {
    Bucket *b = bucket_of(key);
    u64 word = atomic_load(&b->word);
    if (is_own(word, own_word(key))) return (i32) ((word & COUNT_MASK) / COUNT_ONE) + 1;
    lock(&b->lock);
    const Monitor *m = find_monitor(b, key);
    i32 count = m && m->owner == peer ? (i32) m->count : 0;
    unlock(&b->lock);
    return count;
}

bool eer_monitor_is_locked(const void *key) {
    Bucket *b = bucket_of(key);
    if (atomic_load(&b->word) >> 19 << 3 == (u64) (uintptr_t) key) return true;
    lock(&b->lock);
    const Monitor *m = find_monitor(b, key);
    bool is_locked = m && m->owner;
    unlock(&b->lock);
    return is_locked;
}

/* Gives the lock away until another thread notifies `condition`. Returns 1 for that, 0 when the time
 * is over, -1 after an interrupt, and -2 if this thread does not have the lock. */
i32 eer_monitor_wait(const void *key, const void *condition, i64 ns, bool can_interrupt) {
    eer_stack_probe();
    if (can_interrupt && take_interrupt()) return -1;
    i64 until = deadline(ns);
    Bucket *b = bucket_of(key);
    lock(&b->lock);
    use_monitors(b);
    Monitor *m = find_monitor(b, key);
    if (!m || m->owner != peer) {
        if (!b->first) atomic_store(&b->word, 0);
        unlock(&b->lock);
        return -2;
    }
    Waiter w = {.peer = peer, .condition = condition};
    append(&m->waiting, &w);
    u32 count = m->count;
    m->owner = NULL;
    peer->held--;
    m->users++;
    leave(b, m);
    i32 result;
    for (;;) {
        u32 signal = atomic_load(&peer->signal);
        result = 2;
        if (w.is_notified) result = 1;
        else if (can_interrupt && take_interrupt()) result = -1;
        else if (until != FOREVER && now_ns() >= until) result = 0;
        if (result != 2) break;
        unlock(&b->lock);
        sleep_on(&peer->signal, signal, until);
        lock(&b->lock);
    }
    if (!w.is_notified) drop(&m->waiting, &w);
    enter_slowly(b, m, count, FOREVER, false);
    unlock(&b->lock);
    return result;
}

/* Returns false if this thread does not have the lock. */
bool eer_monitor_notify(const void *key, const void *condition, bool all) {
    Bucket *b = bucket_of(key);
    if (is_own(atomic_load(&b->word), own_word(key))) return true; /* nobody waits */
    lock(&b->lock);
    Monitor *m = find_monitor(b, key);
    bool is_owner = m && m->owner == peer;
    if (is_owner) {
        for (Waiter **link = &m->waiting; *link;) {
            Waiter *w = *link;
            if (w->condition != condition) {
                link = &w->next;
                continue;
            }
            *link = w->next;
            w->is_notified = true;
            wake(&w->peer->signal);
            if (!all) break;
        }
    }
    unlock(&b->lock);
    return is_owner;
}

/* Every use of `Dog.class` makes a new object, but all of them are the same lock: this one. */
typedef struct ClassLock {
    struct ClassLock *next;
    i32 size;
    char name[];
} ClassLock;

void *eer_monitor_of_class(const EerString *name) {
    static ClassLock *_Atomic all[64];
    ClassLock *_Atomic *list = &all[(u32) eer_String_hashCode((EerString *) name) % 64];
    i32 size = eer_string_size(name);
    ClassLock *first = atomic_load(list), *added = NULL;
    for (;;) {
        for (ClassLock *c = first; c; c = c->next) {
            if (c->size == size && memcmp(c->name, name->data, (size_t) size) == 0) {
                free(added);
                return c;
            }
        }
        if (!added) {
            added = malloc(sizeof *added + (size_t) size);
            if (!added) eer_throw_out_of_memory();
            added->size = size;
            memcpy(added->name, name->data, (size_t) size);
        }
        added->next = first;
        if (atomic_compare_exchange_strong(list, &first, added)) return added;
    }
}

/* ----- static fields that are set on first use ----- */

/* Returns true to the one thread that has to set them. Others wait until that is done, but the
 * thread itself may go on, since code that it runs can use the class. */
bool eer_class_begin(EerClassState *state) {
    if (atomic_load(&state->owner) == peer) return false;
    eer_monitor_enter(state, -1, false);
    if (atomic_load(&state->is_ready)) {
        eer_monitor_exit(state);
        return false;
    }
    atomic_store(&state->owner, peer);
    return true;
}

void eer_class_end(EerClassState *state) {
    atomic_store(&state->is_ready, true);
    atomic_store(&state->owner, NULL);
    eer_monitor_exit(state);
}

/* ----- threads ----- */

static Peer *new_peer(void) {
    lock(&peers_lock);
    Peer *p = unused_peers;
    if (p) unused_peers = p->next;
    else if ((p = calloc(1, sizeof *p)) && peer_count < MAX_PEERS) {
        p->index = peer_count++;
        peers[p->index] = p;
    }
    unlock(&peers_lock);
    if (!p) return NULL;
    p->is_interrupted = p->has_permit = false;
    return p;
}

static void free_peer(Peer *p) {
    if (p->held) return; /* some locks still say that they belong to it */
    lock(&peers_lock);
    p->next = unused_peers;
    unused_peers = p;
    unlock(&peers_lock);
}

typedef struct Handover {
    void *thread;
    Peer *peer;
    bool is_daemon;
    _Atomic u32 is_taken;
} Handover;

/* In programs that start threads, this function of the class `Thread` exists. */
void eer_thread_main(void *thread) __attribute__((weak));

static __attribute__((noinline)) void run_object(Handover *h) {
    eer_gc_add_thread_roots(&current_thread, &current_thread + 1);
    current_thread = h->thread;
    wake(&h->is_taken);
    eer_thread_main(current_thread);
    lock(&peers_lock);
    atomic_store(&peer->object, NULL);
    unlock(&peers_lock);
    current_thread = NULL;
}

static __attribute__((noinline)) void run_thread(void *p) {
    Handover *h = p;
    peer = h->peer;
    bool is_daemon = h->is_daemon;
    eer_gc_register_thread(__builtin_frame_address(0));
    run_object(h);
    eer_gc_unregister_thread();
    free_peer(peer);
    if (!is_daemon && atomic_fetch_sub(&running, 1) == 1) wake_all(&running);
}

#define THREAD_STACK ((size_t) 16 << 20)
#define MAX_STACK ((size_t) 16 << 30)

/* Returns the number by which `interrupt` knows the thread, or 0 if the system has no room for it. */
i64 eer_Thread_begin(void *thread, bool is_daemon, i64 stack) {
    eer_stack_probe();
    Handover h = {.thread = thread, .peer = new_peer(), .is_daemon = is_daemon};
    if (!h.peer) return 0;
    atomic_store(&h.peer->object, thread);
    has_threads = true;
    if (!is_daemon) atomic_fetch_add(&running, 1);
    size_t size = stack > (i64) MAX_STACK ? MAX_STACK : stack > (i64) THREAD_STACK ? (size_t) stack : THREAD_STACK;
    EerThreadHandle handle;
    if (!eer_start_on_stack(&handle, run_thread, &h, size)) {
        if (!is_daemon) atomic_fetch_sub(&running, 1);
        free_peer(h.peer);
        return 0;
    }
#ifdef _WIN32
    CloseHandle(handle);
#else
    pthread_detach(handle);
#endif
    i64 number = (i64) h.peer;
    /* The collector finds the object here until the new thread has it. */
    while (!atomic_load(&h.is_taken)) sleep_on(&h.is_taken, 0, FOREVER);
    EER_KEEP_ALIVE(thread);
    return number;
}

void eer_wait_for_threads(void) {
    for (u32 n; (n = atomic_load(&running));) sleep_on(&running, n, FOREVER);
}

void *eer_Thread_running(void) { return current_thread; }

i64 eer_Thread_adopt(void *thread) {
    eer_gc_add_thread_roots(&current_thread, &current_thread + 1);
    atomic_store(&peer->object, thread);
    current_thread = thread;
    return (i64) peer;
}

/* The thread may have ended long ago, and another one may have its number. */
static void signal_thread(const void *thread, i64 number, bool interrupt) {
    Peer *p = (Peer *) number;
    if (!p) return;
    lock(&peers_lock);
    if (atomic_load(&p->object) == thread) {
        atomic_store(interrupt ? &p->is_interrupted : &p->has_permit, true);
        wake(&p->signal);
    }
    unlock(&peers_lock);
}
void eer_Thread_signal(void *thread, i64 number) { signal_thread(thread, number, true); }
void eer_Thread_permit(void *thread, i64 number) { signal_thread(thread, number, false); }

bool eer_Thread_isMarked(void *thread, i64 number) {
    const Peer *p = (const Peer *) number;
    return p && atomic_load(&p->object) == thread && atomic_load(&p->is_interrupted);
}

bool eer_Thread_interrupted(void) { return take_interrupt(); }

/* Returns false after an interrupt. */
bool eer_Thread_pause(i64 ns) {
    for (i64 until = deadline(ns);;) {
        u32 signal = atomic_load(&peer->signal);
        if (take_interrupt()) return false;
        if (now_ns() >= until) return true;
        sleep_on(&peer->signal, signal, until);
    }
}

void eer_Thread_park(i64 ns) {
    i64 until = deadline(ns);
    u32 signal = atomic_load(&peer->signal);
    if (atomic_exchange(&peer->has_permit, false) || atomic_load(&peer->is_interrupted)) return;
    sleep_on(&peer->signal, signal, until);
    atomic_store(&peer->has_permit, false);
}

#ifdef _WIN32
void eer_Thread_yield(void) { SwitchToThread(); }
#else
void eer_Thread_yield(void) { sched_yield(); }
#endif
