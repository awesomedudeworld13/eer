/* Special cases, one function each. Usage: cases [name...], or without names for all of them. */
#include "../../../runtime/eer_rt.h"
#include "../../../runtime/memory.c"
#include <setjmp.h>

#define FAIL(...) (fprintf(stderr, "cases.c:%d: ", __LINE__), fprintf(stderr, __VA_ARGS__), fputc('\n', stderr), abort())
#define EXPECT(x) do { if (!(x)) FAIL("expected %s", #x); } while (0)
#define HIDE(p) (~(uintptr_t) (p))
#define SHOW(h) ((void *) ~(h))

static jmp_buf *on_out_of_memory;
void eer_throw_out_of_memory(void) {
    if (on_out_of_memory) longjmp(*on_out_of_memory, 1);
    FAIL("out of memory");
}

/* Nothing in these tests runs into the end of a stack; test/overflow.c does that. */
void eer_stack_probe(void) {}

typedef struct Node {
    const EerType *type;
    struct Node *next;
    u64 value;
} Node;
static const u32 node_refs[] = {offsetof(Node, next)};
static const EerType NODE = {"Node", "", sizeof(Node), 0, EER_KIND_OBJECT, .ref_count = 1, .refs = node_refs};
static const EerType EMPTY = {"Empty", "", 8, 0, EER_KIND_OBJECT, .ref_count = 0, .refs = NULL};
static const EerType BYTES = {"byte[]", "", 16, 1, EER_KIND_ARRAY, .ref_count = 0, .refs = NULL};
static const EerType LONGS = {"long[]", "", 16, 8, EER_KIND_ARRAY, .ref_count = 0, .refs = NULL};
static const EerType REFS = {"Node[]", "", 16, 8, EER_KIND_REF_ARRAY, .ref_count = 0, .refs = NULL};
typedef struct Pair {
    Node *a;
    u32 number;
    Node *b;
} Pair;
static const u32 pair_refs[] = {offsetof(Pair, a), offsetof(Pair, b)};
static const EerType PAIRS = {"Pair[]", "", 16, sizeof(Pair), EER_KIND_STRUCT_ARRAY, .ref_count = 2, .refs = pair_refs};

#define DATA(T, array) ((T *) ((char *) (array) + 16))
#define COLD __attribute__((noinline))

/* A place that the collector knows, and one that it does not. */
static void *root;
static void *volatile unknown;

static u64 random_state = 1;
static u64 rnd(u64 n) {
    random_state = random_state * 6364136223846793005 + 1442695040888963407;
    return (random_state >> 33) % n;
}

/* Clears what earlier calls left on the stack, then collects. */
static COLD void clear_stack(int again) {
    volatile char junk[10000];
    for (size_t i = 0; i < sizeof junk; i++) junk[i] = 0;
    if (again) clear_stack(again - 1);
}

static COLD void collect_clean(void) {
    clear_stack(1);
    eer_gc_collect();
}

static size_t resident(void) {
    long pages = 0, all;
    FILE *f = fopen("/proc/self/statm", "r");
    if (fscanf(f, "%ld %ld", &all, &pages) != 2) pages = 0;
    fclose(f);
    return (size_t) pages * 4096;
}

static Node *node(u64 value) {
    Node *n = eer_new(&NODE, sizeof(Node));
    EXPECT(n->type == &NODE && !n->next && !n->value);
    n->value = value;
    return n;
}

/* ----- cases ----- */

/* Objects of every size are zero, even in memory that was used before, and do not overlap. */
static void test_sizes(void) {
    const u32 count = 3000;
    for (int round = 0; round < 6; round++) {
        root = eer_new_array(&REFS, count);
        for (u32 i = 0; i < count; i++) {
            u32 n = round < 2 ? i : round < 4 ? (u32) rnd(3000) : (u32) rnd(100000);
            char *p = eer_new_array(&BYTES, n);
            EXPECT((uintptr_t) p % 8 == 0);
            EXPECT(((EerArray *) p)->length == n);
            for (u32 j = 0; j < n; j++) if (p[16 + j]) FAIL("a new array of %u bytes is not zero at %u", n, j);
            memset(p + 16, (int) (i % 255 + 1), n);
            DATA(void *, root)[i] = p;
        }
        collect_clean();
        for (u32 i = 0; i < count; i++) {
            u8 *p = DATA(void *, root)[i];
            for (u32 j = 0; j < ((EerArray *) p)->length; j++) if (p[16 + j] != (u8) (i % 255 + 1)) FAIL("array %u was changed", i);
        }
    }
}

static void test_empty_objects(void) {
    void *a = eer_new(&EMPTY, 8), *b = eer_new(&EMPTY, 8);
    EXPECT(a != b);
    root = eer_new_array(&REFS, 1000);
    for (int i = 0; i < 1000; i++) DATA(void *, root)[i] = eer_new(&EMPTY, 8);
    collect_clean();
    for (int i = 0; i < 1000; i++) {
        EXPECT(*(const EerType **) DATA(void *, root)[i] == &EMPTY);
        for (int j = 0; j < i; j++) EXPECT(DATA(void *, root)[i] != DATA(void *, root)[j]);
    }
}

/* Marking must not need stack space or much memory for long chains. */
static COLD void make_list(u64 count) {
    root = NULL;
    for (u64 i = 0; i < count; i++) {
        Node *n = node(i);
        n->next = root;
        root = n;
    }
}

static COLD void check_list(u64 count) {
    for (Node *n = root; n; n = n->next) EXPECT(n->value == --count);
    EXPECT(count == 0);
}

static void test_long_list(void) {
    const u64 count = 10000000;
    make_list(count);
    collect_clean();
    collect_clean();
    check_list(count);
    EXPECT(eer_gc_stats.live_bytes >= count * 24 && eer_gc_stats.live_bytes < count * 25);
    root = NULL;
    collect_clean();
    EXPECT(eer_gc_stats.live_bytes < 2 * MB);
}

static void test_huge_arrays(void) {
    const i64 count = 5000000;
    root = eer_new_array(&REFS, count);
    for (i64 i = 0; i < count; i++) if (i % 3 != 1) DATA(Node *, root)[i] = node((u64) i);
    collect_clean();
    for (i64 i = 0; i < count; i++) EXPECT(i % 3 == 1 ? !DATA(Node *, root)[i] : DATA(Node *, root)[i]->value == (u64) i);
    root = eer_new_array(&PAIRS, count / 2);
    for (i64 i = 0; i < count / 2; i++) DATA(Pair, root)[i] = (Pair) {node((u64) i), (u32) i, i % 2 ? node(7 * (u64) i) : NULL};
    collect_clean();
    for (i64 i = 0; i < count / 2; i++) {
        Pair p = DATA(Pair, root)[i];
        EXPECT(p.a->value == (u64) i && p.number == (u32) i && (i % 2 ? p.b->value == 7 * (u64) i : !p.b));
    }
    root = eer_new_array(&BYTES, (i64) 3 << 30);
    DATA(u8, root)[((size_t) 3 << 30) - 1] = 1;
    collect_clean();
    EXPECT(eer_gc_stats.live_bytes > (size_t) 3 << 30);
    EXPECT(DATA(u8, root)[((size_t) 3 << 30) - 1] == 1);
}

/* A pointer to anywhere in an object, or just past the end of an array, keeps it alive. */
static COLD void make_hidden(uintptr_t *hidden, void **inside, int n) {
    for (int i = 0; i < n; i++) {
        i64 length = i % 3 == 0 ? (i64) rnd(20) : i % 3 == 1 ? (i64) rnd(1000) : (i64) rnd(30000);
        char *p = eer_new_array(&LONGS, length);
        for (i64 j = 0; j < length; j++) DATA(u64, p)[j] = (u64) i * 1000003 + (u64) j;
        hidden[i] = HIDE(p);
        inside[i] = p + (i % 2 ? 16 + length * 8 : (i64) rnd((u64) length * 8 + 17));
    }
}

static void test_inner_pointers(void) {
    enum { COUNT = 600 };
    uintptr_t hidden[COUNT];
    void *inside[COUNT];
    for (int round = 0; round < 5; round++) {
        make_hidden(hidden, inside, COUNT);
        __asm__ volatile("" : : "r"(inside) : "memory");
        collect_clean();
        for (int i = 0; i < 20000; i++) memset((char *) eer_new_array(&LONGS, 1 + (i64) rnd(100)) + 16, 255, 8);
        for (int i = 0; i < 2000; i++) { i64 n = (i64) rnd(20000); memset((char *) eer_new_array(&LONGS, n) + 16, 255, (size_t) n * 8); }
        collect_clean();
        for (int i = 0; i < COUNT; i++) {
            void *p = SHOW(hidden[i]);
            EXPECT(*state_of((uintptr_t) p) & OBJECT && *(const EerType **) p == &LONGS);
            for (i64 j = 0; j < ((EerArray *) p)->length; j++) EXPECT(DATA(u64, p)[j] == (u64) i * 1000003 + (u64) j);
        }
    }
}

/* Nothing but pointers to objects keeps objects alive: not even old ones to free memory. */
static COLD void make_garbage(uintptr_t *hidden, int n) {
    for (int i = 0; i < n; i++) hidden[i] = HIDE(i % 3 ? (void *) node(1) : eer_new_array(&LONGS, 1000));
}

static void test_stale_pointers(void) {
    enum { COUNT = 3000 };
    static uintptr_t hidden[COUNT];
    static void *stale[COUNT];
    collect_clean();
    make_garbage(hidden, COUNT);
    collect_clean();
    eer_gc_add_roots(stale, stale + COUNT);
    int freed = 0;
    for (int i = 0; i < COUNT; i++) {
        stale[i] = SHOW(hidden[i]);
        if (!*state_of(~hidden[i])) freed++;
    }
    EXPECT(freed > COUNT * 9 / 10);
    collect_clean();
    int back = 0;
    for (int i = 0; i < COUNT; i++) if (*state_of(~hidden[i]) & OBJECT) back++;
    EXPECT(back <= COUNT - freed + 200); /* a few cells may have been set aside for new objects */
    memset(stale, 0, sizeof stale);
}

/* The heap must not grow while the amount of live data stays the same. */
static void churn(int steps, int slots, u64 (*size)(void), size_t limit) {
    root = eer_new_array(&REFS, slots);
    size_t live = 0, most = 0, heap_most = 0;
    for (int i = 0; i < steps; i++) {
        size_t at = rnd((u64) slots), n = size();
        EerArray **slot = &DATA(EerArray *, root)[at];
        if (*slot) {
            u8 *data = DATA(u8, *slot);
            size_t length = (size_t) (*slot)->length;
            if (length) EXPECT(data[0] == (u8) at && data[length / 2] == (u8) at && data[length - 1] == (u8) at);
            live -= length;
        }
        *slot = eer_new_array(&BYTES, (i64) n);
        u8 *data = DATA(u8, *slot);
        if (n) data[0] = data[n / 2] = data[n - 1] = (u8) at;
        live += n;
        if (live > most) most = live;
        if (heap.used * BLOCK > heap_most) heap_most = heap.used * BLOCK;
        if (heap_most > limit) FAIL("the heap has grown to %zu MB for %zu MB of data", heap_most / MB, live / MB);
    }
    printf("  at most %.0f MB of data, heap at most %.0f MB, %.0f MB resident\n", (double) most / MB, (double) heap_most / MB, (double) resident() / MB);
}
static u64 large_size(void) { return rnd(4) ? rnd(200000) : rnd(8000000); }
static u64 medium_size(void) { return rnd(3) ? 1000 + rnd(3000) : 30000 + rnd(5000); }
static u64 any_size(void) { return rnd(100) ? rnd(300) : rnd(50) ? rnd(20000) : rnd(1000000); }
static void test_large_churn(void) { churn(20000, 200, large_size, 1000 * MB); }
static void test_medium_churn(void) { churn(1000000, 5000, medium_size, 250 * MB); }
static void test_mixed_churn(void) { churn(3000000, 100000, any_size, 300 * MB); }

/* First many small objects, of which a few survive, and then larger ones: memory can change its use. */
static void test_fragmentation(void) {
    enum { COUNT = 400000 };
    size_t most = 0;
    for (u32 round = 0; round < 40; round++) {
        u32 length = (u32) 8 << (round % 8);
        void *old = root;
        root = eer_new_array(&REFS, COUNT / 50);
        for (u32 i = 0; i < COUNT / 50; i++) if (old && i % 3) DATA(void *, root)[i] = DATA(void *, old)[i];
        for (u32 i = 0; i < COUNT; i++) {
            void *p = eer_new_array(&BYTES, length);
            if (i % 50 == 0 && i / 50 % 3 == 0) DATA(void *, root)[i / 50] = p;
        }
        if (heap.used > most) most = heap.used;
    }
    printf("  heap at most %.0f MB\n", (double) most * BLOCK / MB);
    EXPECT(most * BLOCK < 250 * MB);
}

/* Running out of memory is an error that the program can handle. */
/* Not in the function of the test, where a pointer to the array could stay behind on the stack. */
static COLD void make_bytes(i64 length) { root = eer_new_array(&BYTES, length); }

static COLD void fill_memory(void) {
    for (;;) {
        Node *n = node(0);
        n->next = root;
        root = n;
    }
}

static void test_out_of_memory(void) {
    u32 max = heap.max;
    heap.max = heap.usual_max = 64 * MB / BLOCK;
    root = NULL;
    collect_clean();
    for (int round = 0; round < 3; round++) {
        jmp_buf jump;
        on_out_of_memory = &jump;
        volatile int thrown = 0;
        if (setjmp(jump) == 0) fill_memory();
        else thrown = 1;
        EXPECT(thrown && heap.used <= heap.max && eer_gc_stats.live_bytes > 55 * MB);
        root = NULL;
        for (i64 length = 80 << 20; length < INT64_MAX / 16; length *= 16) {
            thrown = 0;
            if (setjmp(jump) == 0) root = eer_new_array(&LONGS, length);
            else thrown = 1;
            if (!thrown) FAIL("no error for %lld elements", (long long) length);
        }
        on_out_of_memory = NULL;
        collect_clean(); /* a leftover on the stack could still point to the list */
        make_bytes(40 << 20); /* there is room again */
        root = NULL;
        for (int i = 0; i < 3000000; i++) node(1);
    }
    heap.max = heap.usual_max = max;
}

/* Memory goes back to the system some time after it was needed. */
static void test_release(void) {
    root = NULL;
    collect_clean();
    make_bytes(500 << 20);
    memset(DATA(u8, root), 1, 500 << 20);
    size_t before = resident();
    root = NULL;
    for (int i = 0; i < 20; i++) collect_clean();
    size_t after = resident();
    printf("  %zu MB resident, then %zu MB\n", before / MB, after / MB);
    EXPECT(before > 500 * MB && after < 150 * MB);
    make_bytes(500 << 20);
    for (size_t i = 0; i < (size_t) 500 << 20; i += 512) EXPECT(DATA(u8, root)[i] == 0);
}

/* ----- threads ----- */

static _Atomic int phase;
static _Atomic bool done;

static void *collect_often(void *arg) {
    (void) arg;
    eer_gc_register_thread(__builtin_frame_address(0));
    while (!done) {
        eer_gc_collect();
        for (int i = 0; i < 3000; i++) memset((char *) eer_new_array(&LONGS, 10) + 16, 255, 80);
        phase++;
    }
    eer_gc_unregister_thread();
    return NULL;
}

/* An object is found even if the only pointer to it is in a register, of whatever kind, or in the part
 * below the stack pointer that functions may use on some systems. */
#ifdef __x86_64__
#define ONLY_IN(name, target, load, store)                                         \
    target static COLD void in_##name(void) {                                      \
        for (int i = 0; i < 20; i++) {                                             \
            u64 *p = eer_new_array(&LONGS, 10);                                    \
            for (int j = 0; j < 10; j++) p[2 + j] = 0x123456789 + (u64) j;         \
            int until = phase + 3;                                                 \
            __asm__ volatile(load "\n xor %0, %0\n"                                \
                "1: pause\n cmp %2, %1\n js 1b\n" store                            \
                : "+a"(p) : "m"(phase), "c"(until) : "rbx", "rdi", "r11", "r15", "xmm0", "xmm15", "cc", "memory"); \
            EXPECT(*state_of((uintptr_t) p) & OBJECT);                             \
            for (int j = 0; j < 10; j++) EXPECT(p[2 + j] == 0x123456789 + (u64) j); \
        }                                                                          \
    }
ONLY_IN(rbx, , "mov %0, %%rbx", "mov %%rbx, %0")
ONLY_IN(rdi, , "mov %0, %%rdi", "mov %%rdi, %0")
ONLY_IN(r11, , "mov %0, %%r11", "mov %%r11, %0")
ONLY_IN(r15, , "mov %0, %%r15", "mov %%r15, %0")
ONLY_IN(xmm0, , "movq %0, %%xmm0", "movq %%xmm0, %0")
ONLY_IN(xmm15, , "movq %0, %%xmm15", "movq %%xmm15, %0")
ONLY_IN(upper_ymm15, __attribute__((target("avx"))), "vmovq %0, %%xmm15\n vperm2f128 $8, %%ymm15, %%ymm15, %%ymm15",
    "vextractf128 $1, %%ymm15, %%xmm15\n vmovq %%xmm15, %0\n vpxor %%xmm15, %%xmm15, %%xmm15")
ONLY_IN(zmm31, __attribute__((target("avx512f"))), "vmovq %0, %%xmm31", "vmovq %%xmm31, %0\n vpxorq %%zmm31, %%zmm31, %%zmm31")
ONLY_IN(red_zone, , "mov %0, -128(%%rsp)", "mov -128(%%rsp), %0")
static void in_each_register(void) {
    in_rbx(), in_rdi(), in_r11(), in_r15(), in_xmm0(), in_xmm15(), in_red_zone();
    if (__builtin_cpu_supports("avx")) in_upper_ymm15();
    if (__builtin_cpu_supports("avx512f")) in_zmm31();
}
#elif defined(__aarch64__)
#define ONLY_IN(name, load, store)                                                 \
    static COLD void in_##name(void) {                                             \
        for (int i = 0; i < 20; i++) {                                             \
            u64 *p = eer_new_array(&LONGS, 10);                                    \
            for (int j = 0; j < 10; j++) p[2 + j] = 0x123456789 + (u64) j;         \
            int until = phase + 3, now;                                            \
            __asm__ volatile(load "\n mov %0, xzr\n"                               \
                "1: yield\n ldr %w1, %2\n cmp %w1, %w3\n b.mi 1b\n" store          \
                : "+r"(p), "=&r"(now) : "m"(phase), "r"(until) : "x5", "x19", "x28", "v0", "v8", "v31", "cc", "memory"); \
            EXPECT(*state_of((uintptr_t) p) & OBJECT);                             \
            for (int j = 0; j < 10; j++) EXPECT(p[2 + j] == 0x123456789 + (u64) j); \
        }                                                                          \
    }
ONLY_IN(x5, "mov x5, %0", "mov %0, x5\n mov x5, xzr")
ONLY_IN(x19, "mov x19, %0", "mov %0, x19\n mov x19, xzr")
ONLY_IN(x28, "mov x28, %0", "mov %0, x28\n mov x28, xzr")
ONLY_IN(d0, "fmov d0, %0", "fmov %0, d0\n fmov d0, xzr")
ONLY_IN(d8, "fmov d8, %0", "fmov %0, d8\n fmov d8, xzr")
ONLY_IN(upper_v31, "movi v31.2d, #0\n mov v31.d[1], %0", "mov %0, v31.d[1]\n movi v31.2d, #0")
static void in_each_register(void) { in_x5(), in_x19(), in_x28(), in_d0(), in_d8(), in_upper_v31(); }
#endif

static void test_registers(void) {
    static char signals[64 * KB];
    stack_t old;
    pthread_t t;
    done = false;
    pthread_create(&t, NULL, collect_often, NULL);
    sigaltstack(&(stack_t) {.ss_flags = SS_DISABLE}, &old);
    in_each_register();
    sigaltstack(&(stack_t) {.ss_sp = signals, .ss_size = sizeof signals}, NULL);
    in_each_register();
    sigaltstack(&old, NULL);
    done = true;
    pthread_join(t, NULL);
}

/* Calls f() while the pointers in `hidden` are only in registers that every function has to preserve.
 * *clear, which kept those objects alive until now, is set to NULL. */
void hold_in_registers(uintptr_t *hidden, void (*f)(void), void **clear);
#ifdef __x86_64__
#define SAVED_REGISTERS 6
__asm__(".text\n.globl hold_in_registers\nhold_in_registers:\n"
    "push %rbx\n push %rbp\n push %r12\n push %r13\n push %r14\n push %r15\n push %rdi\n"
    "mov 0(%rdi), %rbx\n mov 8(%rdi), %rbp\n mov 16(%rdi), %r12\n mov 24(%rdi), %r13\n mov 32(%rdi), %r14\n mov 40(%rdi), %r15\n"
    "not %rbx\n not %rbp\n not %r12\n not %r13\n not %r14\n not %r15\n"
    "movq $0, (%rdx)\n call *%rsi\n mov (%rsp), %rdi\n"
    "not %rbx\n not %rbp\n not %r12\n not %r13\n not %r14\n not %r15\n"
    "mov %rbx, 0(%rdi)\n mov %rbp, 8(%rdi)\n mov %r12, 16(%rdi)\n mov %r13, 24(%rdi)\n mov %r14, 32(%rdi)\n mov %r15, 40(%rdi)\n"
    "pop %rdi\n pop %r15\n pop %r14\n pop %r13\n pop %r12\n pop %rbp\n pop %rbx\n ret\n");
#elif defined(__aarch64__)
#define SAVED_REGISTERS 12 /* x19 to x28, d8 and d15 */
#define FLIP "mvn x19, x19\n mvn x20, x20\n mvn x21, x21\n mvn x22, x22\n mvn x23, x23\n mvn x24, x24\n mvn x25, x25\n mvn x26, x26\n mvn x27, x27\n mvn x28, x28\n mvn v8.8b, v8.8b\n mvn v15.8b, v15.8b\n"
__asm__(".text\n.globl hold_in_registers\n.type hold_in_registers, %function\nhold_in_registers:\n"
    "stp x29, x30, [sp, #-128]!\n stp x19, x20, [sp, #16]\n stp x21, x22, [sp, #32]\n stp x23, x24, [sp, #48]\n stp x25, x26, [sp, #64]\n stp x27, x28, [sp, #80]\n stp d8, d15, [sp, #96]\n str x0, [sp, #112]\n"
    "ldp x19, x20, [x0]\n ldp x21, x22, [x0, #16]\n ldp x23, x24, [x0, #32]\n ldp x25, x26, [x0, #48]\n ldp x27, x28, [x0, #64]\n ldp d8, d15, [x0, #80]\n"
    FLIP "str xzr, [x2]\n blr x1\n ldr x0, [sp, #112]\n" FLIP
    "stp x19, x20, [x0]\n stp x21, x22, [x0, #16]\n stp x23, x24, [x0, #32]\n stp x25, x26, [x0, #48]\n stp x27, x28, [x0, #64]\n stp d8, d15, [x0, #80]\n"
    "ldp d8, d15, [sp, #96]\n ldp x27, x28, [sp, #80]\n ldp x25, x26, [sp, #64]\n ldp x23, x24, [sp, #48]\n ldp x21, x22, [sp, #32]\n ldp x19, x20, [sp, #16]\n ldp x29, x30, [sp], #128\n ret\n");
#endif

static COLD void make_some(uintptr_t *hidden, int n) {
    root = eer_new_array(&REFS, n);
    for (int i = 0; i < n; i++) hidden[i] = HIDE(DATA(void *, root)[i] = eer_new_array(&BYTES, 1000));
}

/* Another thread wants to collect while this one is busy, as when it makes an object. */
static void stop_when_busy(void) {
    begin_busy();
    while (!self.stop_later) os_pause(0);
    end_busy();
}

/* The registers are found in that case, too, and in the thread that collects. */
static void test_saved_registers(void) {
    pthread_t t;
    for (int round = 0; round < 200; round++) {
        uintptr_t hidden[SAVED_REGISTERS];
        make_some(hidden, SAVED_REGISTERS);
        clear_stack(1);
        bool alone = round < 100;
        if (round == 100) {
            done = false;
            pthread_create(&t, NULL, collect_often, NULL);
        }
        hold_in_registers(hidden, alone ? eer_gc_collect : stop_when_busy, &root);
        for (int i = 0; i < SAVED_REGISTERS; i++) if (!(*state_of(~hidden[i]) & OBJECT)) FAIL("the object in register %d was lost in round %d", i, round);
    }
    done = true;
    pthread_join(t, NULL);
}

/* ----- stacks ----- */

typedef struct Deep {
    char *low;         /* the end of the stack; there is no memory below it */
    uintptr_t *hidden; /* objects with their number as value */
    size_t count;
} Deep;

/* Calls itself until the stack is nearly full, too full for the registers that a signal stores. Every
 * call has the only pointer to one object. */
static COLD void descend(const Deep *d, size_t i) {
    Node *volatile mine = SHOW(d->hidden[i]);
    DATA(void *, root)[i] = NULL;
    if ((size_t) ((char *) __builtin_frame_address(0) - d->low) > 900 && i + 1 < d->count) descend(d, i + 1);
    else for (int until = phase + 3; phase - until < 0;) os_pause(0);
    if (!(*state_of(~d->hidden[i]) & OBJECT) || mine->value != i) abort(); /* there may be no space to say more */
}

static COLD void hide_nodes(const Deep *d) {
    root = eer_new_array(&REFS, (i64) d->count);
    for (size_t i = 0; i < d->count; i++) d->hidden[i] = HIDE(DATA(void *, root)[i] = node(i));
}

static void *run_deep(void *arg) {
    const Deep *d = arg;
    sigaltstack(&(stack_t) {.ss_sp = d->low - 128 * KB, .ss_size = 64 * KB}, NULL);
    eer_gc_register_thread(__builtin_frame_address(0));
    for (int i = 0; i < 3; i++) {
        hide_nodes(d);
        clear_stack(1);
        descend(d, 0);
    }
    eer_gc_unregister_thread();
    sigaltstack(&(stack_t) {.ss_flags = SS_DISABLE}, NULL);
    return NULL;
}

/* A thread is stopped while its stack is nearly full, and while the stack grows and shrinks. */
static void test_deep_stacks(void) {
    pthread_t collecting, t;
    done = false;
    pthread_create(&collecting, NULL, collect_often, NULL);
    for (size_t size = 256 * KB; size <= 8 * MB; size *= 32) {
        /* From below: a stack for signals, 64 KB without access, and the stack. */
        char *p = mmap(NULL, 128 * KB + size, PROT_READ | PROT_WRITE, MAP_PRIVATE | MAP_ANONYMOUS, -1, 0);
        Deep d = {p + 128 * KB, malloc(size / 32 * sizeof(uintptr_t)), size / 32};
        mprotect(p + 64 * KB, 64 * KB, PROT_NONE);
        pthread_attr_t attr;
        pthread_attr_init(&attr);
        pthread_attr_setstack(&attr, d.low, size);
        EXPECT(pthread_create(&t, &attr, run_deep, &d) == 0);
        pthread_join(t, NULL);
        pthread_attr_destroy(&attr);
        free(d.hidden);
        munmap(p, 128 * KB + size);
    }
    done = true;
    pthread_join(collecting, NULL);
}

#define PAINTED (60 * KB)

static COLD void paint_stack(void) {
    char paint[PAINTED];
    memset(paint, 0x55, PAINTED);
    __asm__ volatile("" : : "r"(paint) : "memory");
}

__attribute__((no_sanitize("address"))) static COLD size_t unpainted(void) {
    volatile char paint[PAINTED];
    __asm__ volatile("" : : "r"(paint) : "memory");
    size_t i = 0;
    while (i < PAINTED && paint[i] == 0x55) i++;
    return PAINTED - i;
}

static void make_big(void) { eer_new_slow(&BYTES, 100000); }
static void make_small(void) { for (int i = 0; i < 100000; i++) eer_new_slow(&NODE, sizeof(Node)); }
static void roots_twice(void) { eer_gc_add_roots(&root, &root); }

/* Everything that takes a lock calls `eer_stack_probe` first, which makes sure that 64 KB are left. */
static void test_stack_use(void) {
    static const struct { const char *name; void (*run)(void); } uses[] = {
        {"a collection that starts the helpers", eer_gc_collect}, {"a collection", eer_gc_collect},
        {"a big object", make_big}, {"small objects", make_small}, {"more roots", roots_twice},
    };
    root = NULL;
    for (int i = 0; i < 400000; i++) { Node *n = node(0); n->next = root; root = n; }
    bool log = log_collections;
    log_collections = true;
    for (size_t i = 0; i < sizeof uses / sizeof *uses; i++) {
        heap.budget = 0; /* the next one that can will collect */
        paint_stack();
        uses[i].run();
        size_t used = unpainted();
        printf("  %s: %zu bytes of stack\n", uses[i].name, used), fflush(stdout);
        EXPECT(used < 24 * KB && (i > 0 || used > 500));
    }
    log_collections = log;
    root = NULL;
}

/* Threads that wait in the kernel can be stopped too, and go on waiting. */
static int waiting_pipe[2];
static pthread_mutex_t mutex = PTHREAD_MUTEX_INITIALIZER;
static pthread_cond_t cond = PTHREAD_COND_INITIALIZER;

static void *wait_for_input(void *arg) {
    eer_gc_register_thread(__builtin_frame_address(0));
    Node *n = node((u64) (uintptr_t) arg);
    char c = 0;
    EXPECT(read(waiting_pipe[0], &c, 1) == 1 && c == 'x');
    EXPECT(n->type == &NODE && n->value == (u64) (uintptr_t) arg);
    eer_gc_unregister_thread();
    return NULL;
}

static void *wait_for_condition(void *arg) {
    eer_gc_register_thread(__builtin_frame_address(0));
    Node *n = node((u64) (uintptr_t) arg);
    pthread_mutex_lock(&mutex);
    while (!done) pthread_cond_wait(&cond, &mutex);
    pthread_mutex_unlock(&mutex);
    EXPECT(n->type == &NODE && n->value == (u64) (uintptr_t) arg);
    eer_gc_unregister_thread();
    return NULL;
}

/* Signals that do not come from the collector do not confuse it. */
static void *send_signals(void *arg) {
    (void) arg;
    for (int i = 0; !done; i++) {
        kill(getpid(), STOP_SIGNAL);
        usleep((unsigned) (i * 7 % 100));
    }
    return NULL;
}

static void test_waiting_threads(void) {
    pthread_t t[21];
    done = false;
    phase = 0;
    EXPECT(pipe(waiting_pipe) == 0);
    for (int i = 0; i < 20; i++) pthread_create(&t[i], NULL, i % 2 ? wait_for_input : wait_for_condition, (void *) (uintptr_t) i);
    pthread_create(&t[20], NULL, send_signals, NULL);
    for (int i = 0; i < 2000; i++) {
        eer_gc_collect();
        for (int j = 0; j < 1000; j++) node(12345);
    }
    pthread_mutex_lock(&mutex);
    done = true;
    pthread_cond_broadcast(&cond);
    pthread_mutex_unlock(&mutex);
    EXPECT(write(waiting_pipe[1], "xxxxxxxxxx", 10) == 10);
    for (int i = 0; i < 21; i++) pthread_join(t[i], NULL);
    EXPECT(thread_count == 1);
}

/* Threads come and go while others allocate and collect. Printing and malloc go on as well. */
static void *short_life(void *arg) {
    eer_gc_register_thread(__builtin_frame_address(0));
    Node *list = NULL;
    u64 n = (u64) (uintptr_t) arg % 5000;
    for (u64 i = 0; i < n; i++) {
        Node *next = node(i);
        next->next = list;
        list = next;
        if (i % 50 == 0) {
            char *p = malloc(100 + i);
            snprintf(p, 100, "%llu %f", (unsigned long long) i, (double) i);
            free(p);
        }
    }
    for (u64 i = n; i > 0; list = list->next) EXPECT(list->value == --i);
    if (n % 100 == 0) eer_gc_collect();
    eer_gc_unregister_thread();
    return NULL;
}

static void test_many_threads(void) {
    enum { AT_ONCE = 40 };
    pthread_t t[AT_ONCE];
    for (u64 i = 0; i < 6000; i++) {
        if (i >= AT_ONCE) pthread_join(t[i % AT_ONCE], NULL);
        pthread_create(&t[i % AT_ONCE], NULL, short_life, (void *) (uintptr_t) (i * 137));
    }
    for (int i = 0; i < AT_ONCE; i++) pthread_join(t[i], NULL);
    EXPECT(thread_count == 1);
    root = NULL;
    collect_clean();
    EXPECT(eer_gc_stats.live_bytes < 2 * MB);
}

/* Threads that allocate as fast as they can share the heap, and pass objects to each other. */
static Node *_Atomic passed[16];
static void *pass_objects(void *arg) {
    eer_gc_register_thread(__builtin_frame_address(0));
    u64 seed = (u64) (uintptr_t) arg;
    for (u64 i = 0; i < 3000000; i++) {
        Node *n = node(i ^ 0xABCDEF);
        n->next = node(i);
        seed = seed * 6364136223846793005 + 1;
        Node *got = atomic_exchange(&passed[seed >> 60], n);
        if (got) EXPECT(got->type == &NODE && got->next->type == &NODE && got->next->value == (got->value ^ 0xABCDEF));
    }
    eer_gc_unregister_thread();
    return NULL;
}

static void test_passing_objects(void) {
    pthread_t t[6];
    for (u64 i = 0; i < 6; i++) pthread_create(&t[i], NULL, pass_objects, (void *) (uintptr_t) i);
    for (int i = 0; i < 6; i++) pthread_join(t[i], NULL);
    for (int i = 0; i < 16; i++) passed[i] = NULL;
}

/* ----- a mark stack that is too small ----- */

/* Every level puts more references on the stack while the ones before are still waiting. */
static const EerType ANY = {"any", "", 8, 0, EER_KIND_CONSERVATIVE, .ref_count = 0, .refs = NULL};

/* The stack of the marker is too small, so it has to drop references and find them again. */
static void test_overflow(void) {
    enum { LEVELS = 30, WIDTH = 2000, WORDS = 20000 };
    uintptr_t *limit = marker[0].limit;
    if (limit - marker[0].stack > 2 * WIDTH) marker[0].limit = marker[0].stack + 2 * WIDTH;
    void **level = NULL;
    for (int i = 0; i < LEVELS; i++) {
        /* The marker follows the last reference first, while the others wait on its stack. */
        void *array = eer_new_array(&REFS, WIDTH);
        for (int j = 0; j < WIDTH; j++) DATA(void *, array)[j] = level && j == WIDTH - 1 ? (void *) level : (void *) node((u64) (i * WIDTH + j));
        level = array;
    }
    root = level;
    level = NULL;
    collect_clean();
    collect_clean();
    void *array = root;
    for (int i = LEVELS - 1; i >= 0; i--) {
        for (int j = 0; j < WIDTH - (i > 0); j++) EXPECT(*state_of((uintptr_t) DATA(Node *, array)[j]) & OBJECT && DATA(Node *, array)[j]->value == (u64) (i * WIDTH + j));
        array = DATA(void *, array)[WIDTH - 1];
    }
    /* One object alone has more references than fit. They follow the type directly. */
    for (int words = 1; words <= WORDS; words *= WORDS / 2) {
        root = eer_new(&ANY, 8 + (size_t) words * 8);
        for (int i = 1; i <= words; i++) ((Node **) root)[i] = node((u64) i);
        collect_clean();
        for (int i = 1; i <= words; i++) EXPECT(*state_of((uintptr_t) ((Node **) root)[i]) & OBJECT && ((Node **) root)[i]->value == (u64) i);
    }
    marker[0].limit = limit;
}

static const struct {
    const char *name;
    void (*run)(void);
} tests[] = {
    {"stack-use", test_stack_use}, /* first, as long as there are no helpers */
    {"sizes", test_sizes},
    {"empty-objects", test_empty_objects},
    {"long-list", test_long_list},
    {"huge-arrays", test_huge_arrays},
    {"inner-pointers", test_inner_pointers},
    {"stale-pointers", test_stale_pointers},
    {"large-churn", test_large_churn},
    {"medium-churn", test_medium_churn},
    {"mixed-churn", test_mixed_churn},
    {"fragmentation", test_fragmentation},
    {"out-of-memory", test_out_of_memory},
    {"release", test_release},
    {"registers", test_registers},
    {"saved-registers", test_saved_registers},
    {"deep-stacks", test_deep_stacks},
    {"waiting-threads", test_waiting_threads},
    {"many-threads", test_many_threads},
    {"passing-objects", test_passing_objects},
    {"overflow", test_overflow},
};

int main(int argc, char **argv) {
    eer_gc_init();
    eer_gc_register_thread(__builtin_frame_address(0));
    eer_gc_add_roots(&root, &root + 1);
    eer_gc_add_roots((void *) passed, (void *) (passed + 16));
    for (size_t i = 0; i < sizeof tests / sizeof *tests; i++) {
        bool wanted = argc == 1;
        for (int j = 1; j < argc; j++) wanted |= strcmp(argv[j], tests[i].name) == 0;
        if (!wanted) continue;
        collect_clean();
        u64 start = os_now(), pause = eer_gc_stats.pause_ns, collections = eer_gc_stats.collections;
        tests[i].run();
        root = NULL;
        printf("%-16s ok, %.2f s, %.2f s in %llu collections\n", tests[i].name, (double) (os_now() - start) / 1e9,
            (double) (eer_gc_stats.pause_ns - pause) / 1e9, (unsigned long long) (eer_gc_stats.collections - collections));
        fflush(stdout);
    }
    return unknown != NULL;
}
