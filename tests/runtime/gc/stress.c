/* Builds and changes random graphs of objects of all kinds and sizes, in one or more threads, and
 * checks after collections that nothing alive was freed or overwritten and that garbage goes away.
 *
 * Every object can be checked on its own: it has an id, its data follows from the id, and next to
 * every reference stands the id of the object that it should lead to.
 *
 * Usage: stress [seed] [steps] [threads] [thread lifetimes] */
#include "../../../runtime/eer_rt.h"
#include "../../../runtime/memory.c"

#define FAIL(...) (fprintf(stderr, "stress.c:%d: ", __LINE__), fprintf(stderr, __VA_ARGS__), fputc('\n', stderr), abort())

void eer_stack_probe(void) {}
void eer_throw_out_of_memory(void) { FAIL("out of memory"); }

/* ----- objects ----- */

typedef struct Slot { /* a reference and where it should lead */
    void *ref;
    u64 id;
} Slot;

typedef struct Object { /* also for EER_KIND_CONSERVATIVE */
    const EerType *type;
    u64 id;
    Slot slot[]; /* and then data */
} Object;

typedef struct StructArray {
    const EerType *type;
    long long length;
    struct Element {
        u64 data;
        Slot slot;
    } element[];
} StructArray;

typedef struct RefArray { /* element 0 is an id[] with the id and the ids of the other elements */
    const EerType *type;
    long long length;
    void *element[];
} RefArray;

typedef struct Longs {
    const EerType *type;
    long long length;
    u64 element[];
} Longs;

typedef struct Text {
    const EerType *type;
    long long length;
    u32 hash; /* the id */
    u8 data[];
} Text;

#define MAX_REFS 12
#define OBJECT_TYPES 64
static EerType object_type[OBJECT_TYPES];
static u32 object_refs[OBJECT_TYPES][MAX_REFS];
static const EerType conservative_type[3] = {
    {"Conservative 1", "", 32, 0, EER_KIND_CONSERVATIVE, .ref_count = 0, .refs = NULL},
    {"Conservative 3", "", 16 + 3 * 16, 0, EER_KIND_CONSERVATIVE, .ref_count = 0, .refs = NULL},
    {"Conservative 2000", "", 16 + 2000 * 16, 0, EER_KIND_CONSERVATIVE, .ref_count = 0, .refs = NULL},
};
static const u32 struct_refs[] = {offsetof(struct Element, slot.ref)};
static const EerType struct_array = {"Element[]", "", 16, sizeof(struct Element), EER_KIND_STRUCT_ARRAY, .ref_count = 1, .refs = struct_refs};
static const EerType ref_array = {"Object[]", "", 16, 8, EER_KIND_REF_ARRAY, .ref_count = 0, .refs = NULL};
static const EerType long_array = {"long[]", "", 16, 8, EER_KIND_ARRAY, .ref_count = 0, .refs = NULL};
static const EerType id_array = {"id[]", "", 16, 8, EER_KIND_ARRAY, .ref_count = 0, .refs = NULL};
static const EerType text = {"String", "", 24, 0, EER_KIND_STRING, .ref_count = 0, .refs = NULL};

static void make_types(void) {
    static const u32 sizes[] = {16, 32, 48, 64, 80, 96, 112, 128, 136, 200, 264, 304, 520, 1040, 2072, 4104, 8200, 16384, 16392, 40000, 100000};
    for (u32 t = 0; t < OBJECT_TYPES; t++) {
        u32 size = t < 40 ? 16 + t % 20 * 8 : sizes[t % (sizeof sizes / sizeof *sizes)];
        u32 most = (size - 16) / sizeof(Slot), n = t % 7 < 3 ? t % 7 : t % (MAX_REFS + 1);
        if (n > most) n = most;
        for (u32 i = 0; i < n; i++) object_refs[t][i] = 16 + i * (u32) sizeof(Slot);
        object_type[t] = (EerType) {"Object", "", size, 0, EER_KIND_OBJECT, .ref_count = n, .refs = object_refs[t]};
    }
}

static u64 mix(u64 x) {
    x = (x ^ x >> 30) * 0xBF58476D1CE4E5B9;
    x = (x ^ x >> 27) * 0x94D049BB133111EB;
    return x ^ x >> 31;
}

static u64 get_id(void *p) {
    const EerType *type = *(const EerType **) p;
    if (type == &ref_array) return ((Longs *) ((RefArray *) p)->element[0])->element[0];
    if (type == &struct_array) return ((StructArray *) p)->element[0].data;
    if (type == &long_array || type == &id_array) return ((Longs *) p)->element[0];
    if (type == &text) return ((Text *) p)->hash;
    return ((Object *) p)->id;
}

/* ----- one thread's test ----- */

#define ROOTS 24
typedef struct Hidden { /* a root that points inside an object */
    char *inside;
    uintptr_t not_start; /* inverted, so that the collector does not see it */
    u64 id;
} Hidden;

typedef struct Test {
    u64 seed, next_id;
    Slot *thread_roots, *stack_roots, *global_roots; /* `global_roots` belong to the first thread */
    Hidden *hidden;
    u8 *seen; /* a byte for every grain of the heap, or NULL */
    size_t seen_size;
    void **todo;
    size_t todo_size, reachable_bytes, reachable, conservative;
} Test;

static __thread Slot thread_roots[ROOTS];
static Slot global_roots[ROOTS];

static u64 rnd(Test *t, u64 n) {
    t->seed = mix(t->seed + 0x9E3779B97F4A7C15);
    return t->seed % n;
}

static u32 slot_count(void *p) {
    const EerType *type = *(const EerType **) p;
    if (type == &ref_array) return (u32) ((RefArray *) p)->length - 1;
    if (type == &struct_array) return (u32) ((StructArray *) p)->length;
    if (type->kind == EER_KIND_CONSERVATIVE) return (type->size - 16) / (u32) sizeof(Slot);
    if (type->elem_size) return 0;
    return type->ref_count;
}

static void get_slot(void *p, u32 i, void ***ref, u64 **id) {
    const EerType *type = *(const EerType **) p;
    if (type == &ref_array) {
        *ref = &((RefArray *) p)->element[i + 1];
        *id = &((Longs *) ((RefArray *) p)->element[0])->element[i + 1];
        return;
    }
    Slot *slot = type == &struct_array ? &((StructArray *) p)->element[i].slot : &((Object *) p)->slot[i];
    *ref = &slot->ref;
    *id = &slot->id;
}

/* The size that the program asked for. */
static size_t size_of(void *p) {
    const EerType *type = *(const EerType **) p;
    if (type == &text) return sizeof(Text) + (size_t) ((Text *) p)->length + 1;
    if (type->elem_size) return 16 + (size_t) ((EerArray *) p)->length * type->elem_size + 1;
    return type->size;
}

static size_t cell_of(size_t size) { return size > CELL_MAX ? (size + GRAIN - 1) / GRAIN * GRAIN : cell_size[class_of[(size + 7) / 8]]; }

/* Checks everything about an object except what it refers to. */
static void check_object(void *p, u64 id) {
    if ((uintptr_t) p - heap.base >= heap.end * BLOCK) FAIL("%p is not in the heap", p);
    if (!(*state_of((uintptr_t) p) & OBJECT)) FAIL("%p was freed", p);
    const EerType *type = *(const EerType **) p;
    bool known = type == &text || type == &long_array || type == &id_array || type == &ref_array || type == &struct_array ||
        (type >= object_type && type < object_type + OBJECT_TYPES) || (type >= conservative_type && type < conservative_type + 3);
    if (!known) FAIL("%p has a strange type", p);
    if (get_id(p) != id) FAIL("%p (%s) has id %llx, not %llx", p, type->name, (unsigned long long) get_id(p), (unsigned long long) id);
    if (((*state_of((uintptr_t) p) & LEAF) != 0) != eer_is_leaf(type)) FAIL("%p is in the wrong kind of block", p);
    if (type == &text) {
        Text *s = p;
        for (i64 i = 0; i < s->length; i++) if (s->data[i] != (u8) mix(id + (u64) i)) FAIL("%p (String) was changed", p);
        if (s->data[s->length]) FAIL("%p (String) does not end with 0", p);
    } else if (type == &long_array) {
        Longs *a = p;
        i64 step = a->length > 5000 ? 97 : 1;
        for (i64 i = 1; i < a->length; i += step) if (a->element[i] != mix(id + (u64) i)) FAIL("%p (long[]) was changed", p);
    } else if (type == &struct_array) {
        StructArray *a = p;
        for (i64 i = 1; i < a->length; i++) if (a->element[i].data != mix(id + (u64) i)) FAIL("%p (Element[]) was changed", p);
    } else if (type->kind == EER_KIND_OBJECT) {
        u32 words = type->size / 8, step = words > 2000 ? 31 : 1;
        for (u32 i = 2 + type->ref_count * 2; i < words; i += step) if (((u64 *) p)[i] != mix(id + i)) FAIL("%p (object of %u bytes) was changed", p, type->size);
    }
}

static void check_slots(void *p) {
    for (u32 i = 0, n = slot_count(p); i < n; i++) {
        void **ref;
        u64 *id;
        get_slot(p, i, &ref, &id);
        if (!*ref != !*id) FAIL("a reference in %p was changed", p);
        if (*ref) check_object(*ref, *id);
    }
}

static void all_zero(void *p, size_t size) {
    u64 *w = p;
    size_t words = size / 8, step = words > 20000 ? 61 : 1;
    for (size_t i = 1; i < words; i += step) if (w[i]) FAIL("new object %p of %zu bytes is not zero at %zu", p, size, i * 8);
}

/* Makes an object with random contents; its references lead to what `pick` returns. */
static void *pick(Test *t);
static void *new_object(Test *t, bool with_references) {
    u64 id = t->next_id += 2, what = rnd(t, 100);
    void *p;
    if (what < 55) {
        const EerType *type = &object_type[rnd(t, rnd(t, 20) ? 45 : OBJECT_TYPES)];
        p = eer_new(type, type->size);
        all_zero(p, type->size);
        ((Object *) p)->id = id;
        for (u32 i = 2 + type->ref_count * 2; i < type->size / 8; i++) ((u64 *) p)[i] = mix(id + i);
    } else if (what < 70) {
        size_t n = rnd(t, 50) ? rnd(t, 60) : rnd(t, 60000);
        id = (u32) id;
        p = eer_new(&text, sizeof(Text) + n + 1);
        all_zero(p, sizeof(Text) + n + 1);
        ((Text *) p)->length = (long long) n;
        ((Text *) p)->hash = (u32) id;
        for (size_t i = 0; i < n; i++) ((Text *) p)->data[i] = (u8) mix(id + i);
    } else if (what < 80) {
        i64 n = 1 + (i64) (rnd(t, 50) ? rnd(t, 100) : rnd(t, 50) ? rnd(t, 5000) : rnd(t, 200000));
        p = eer_new_array(&long_array, n);
        all_zero((u64 *) p + 1, (size_t) n * 8 + 8);
        ((Longs *) p)->element[0] = id;
        for (i64 i = 1; i < n; i++) ((Longs *) p)->element[i] = mix(id + (u64) i);
    } else if (what < 88) {
        i64 n = 1 + (i64) (rnd(t, 30) ? rnd(t, 20) : rnd(t, 30) ? rnd(t, 3000) : rnd(t, 30000));
        Longs *ids = eer_new_array(&id_array, n);
        RefArray *a = p = eer_new_array(&ref_array, n);
        ids->element[0] = id;
        a->element[0] = ids;
        all_zero((u64 *) p + 2, (size_t) n * 8);
    } else if (what < 96) {
        i64 n = 1 + (i64) (rnd(t, 30) ? rnd(t, 10) : rnd(t, 30) ? rnd(t, 1000) : rnd(t, 20000));
        StructArray *a = p = eer_new_array(&struct_array, n);
        all_zero((u64 *) p + 1, (size_t) n * 24 + 8);
        a->element[0].data = id;
        for (i64 i = 1; i < n; i++) a->element[i].data = mix(id + (u64) i);
    } else {
        const EerType *type = &conservative_type[rnd(t, 30) ? rnd(t, 2) : 2];
        p = eer_new(type, type->size);
        all_zero(p, type->size);
        ((Object *) p)->id = id;
    }
    for (u32 i = 0, n = with_references ? slot_count(p) : 0; i < n && i < 50; i++) {
        void **ref;
        u64 *expected;
        if (rnd(t, 3)) continue;
        get_slot(p, n <= 50 ? i : (u32) rnd(t, n), &ref, &expected);
        void *to = pick(t);
        *ref = to;
        *expected = to ? get_id(to) : 0;
    }
    return p;
}

static Slot *random_root(Test *t) {
    u64 n = rnd(t, t->global_roots ? 3 : 2);
    return &(n == 0 ? t->thread_roots : n == 1 ? t->stack_roots : t->global_roots)[rnd(t, ROOTS)];
}

/* Walks from a random root to some object. */
static void *pick(Test *t) {
    Slot *root = random_root(t);
    void *p = root->ref;
    for (u64 steps = rnd(t, 30); p && steps > 0; steps--) {
        u32 n = slot_count(p);
        if (n == 0) break;
        void **ref;
        u64 *id;
        get_slot(p, (u32) rnd(t, n), &ref, &id);
        if (!*ref) break;
        if (*ref) check_object(*ref, *id);
        p = *ref;
    }
    return p;
}

/* Changes a random reference of an object, if it has any, or one that is still null. */
static bool set_reference(Test *t, void *p, void *to, bool only_null) {
    u32 n = p ? slot_count(p) : 0;
    if (n == 0) return false;
    void **ref;
    u64 *id;
    u32 i = (u32) rnd(t, n);
    get_slot(p, i, &ref, &id);
    for (u32 tries = 0; only_null && *ref; tries++) {
        if (tries == 10) return false;
        i = (i + 1) % n;
        get_slot(p, i, &ref, &id);
    }
    *id = 0;
    *ref = to;
    *id = to ? get_id(to) : 0;
    return true;
}

static void step(Test *t) {
    u64 what = rnd(t, 100);
    if (what < 60) {
        void *p = new_object(t, true);
        for (u32 tries = 0; tries < 6; tries++)
            if (set_reference(t, pick(t), p, true)) return;
        Slot *root = random_root(t);
        if (!root->ref || rnd(t, 100) == 0) *root = (Slot) {p, get_id(p)};
    } else if (what < 75) {
        void *to = rnd(t, 10) == 0 ? NULL : pick(t);
        set_reference(t, pick(t), to, rnd(t, 30) > 0);
    } else if (what < 76) {
        if (rnd(t, 100) == 0) *random_root(t) = (Slot) {0};
    } else if (what < 82) { /* keep an object alive by a pointer into it, or to just after an array */
        Hidden *h = &t->hidden[rnd(t, ROOTS)];
        void *p = pick(t);
        if (!p) return;
        size_t size = size_of(p);
        *h = (Hidden) {(char *) p + (rnd(t, 3) ? rnd(t, size) : size - 1), ~(uintptr_t) p, get_id(p)};
    } else if (what < 97) { /* garbage */
        for (u64 n = rnd(t, 40); n > 0; n--) {
            void *p = new_object(t, false);
            check_object(p, get_id(p));
        }
    } else {
        Hidden *h = &t->hidden[rnd(t, ROOTS)];
        if (h->inside) check_object((void *) ~h->not_start, h->id);
        h->inside = NULL;
    }
}

static void visit(Test *t, void *p, u64 id) {
    check_object(p, id);
    size_t grain = ((uintptr_t) p - heap.base) / GRAIN;
    if (grain >= t->seen_size) FAIL("the heap grew");
    if (t->seen[grain]) return;
    t->seen[grain] = 1;
    t->reachable++;
    t->reachable_bytes += cell_of(size_of(p));
    if (t->reachable > t->todo_size) t->todo = realloc(t->todo, (t->todo_size = t->reachable * 2) * sizeof *t->todo);
    t->todo[t->reachable - 1] = p;
}

/* Checks everything that this thread can reach. */
static void check_all(Test *t) {
    t->reachable = t->reachable_bytes = 0;
    t->seen_size = heap.reserved * (BLOCK / GRAIN);
    if (!t->seen) t->seen = mmap(NULL, t->seen_size, PROT_READ | PROT_WRITE, MAP_PRIVATE | MAP_ANONYMOUS | MAP_NORESERVE, -1, 0);
    for (u32 i = 0; i < ROOTS; i++) {
        if (t->thread_roots[i].ref) visit(t, t->thread_roots[i].ref, t->thread_roots[i].id);
        if (t->stack_roots[i].ref) visit(t, t->stack_roots[i].ref, t->stack_roots[i].id);
        if (t->global_roots && t->global_roots[i].ref) visit(t, t->global_roots[i].ref, t->global_roots[i].id);
        if (t->hidden[i].inside) visit(t, (void *) ~t->hidden[i].not_start, t->hidden[i].id);
    }
    for (size_t at = 0; at < t->reachable; at++) {
        void *p = t->todo[at];
        check_slots(p);
        for (u32 i = 0, n = slot_count(p); i < n; i++) {
            void **ref;
            u64 *id;
            get_slot(p, i, &ref, &id);
            if (*ref) visit(t, *ref, *id);
        }
        if (*(const EerType **) p == &ref_array) visit(t, ((RefArray *) p)->element[0], get_id(p));
    }
    for (size_t at = 0; at < t->reachable; at++) t->seen[((uintptr_t) t->todo[at] - heap.base) / GRAIN] = 0;
}

/* Trees of fresh objects that threads hand to each other. */
static Slot mail[16];
static pthread_mutex_t mail_lock = PTHREAD_MUTEX_INITIALIZER;

static void exchange(Test *t) {
    void *p = new_object(t, false);
    for (int i = 0; i < 20; i++) {
        void *q = new_object(t, false), **ref;
        u32 n = slot_count(q);
        if (n == 0) continue;
        u64 *id;
        get_slot(q, (u32) rnd(t, n), &ref, &id);
        *ref = p;
        *id = get_id(p);
        p = q;
    }
    pthread_mutex_lock(&mail_lock);
    Slot *slot = &mail[rnd(t, 16)], got = *slot;
    slot->ref = p;
    slot->id = get_id(p);
    pthread_mutex_unlock(&mail_lock);
    if (got.ref) {
        check_object(got.ref, got.id);
        check_slots(got.ref);
        *random_root(t) = got;
    }
}

static __attribute__((noinline)) void run(u64 seed, u64 steps, bool alone, bool first) {
    Slot stack_roots[ROOTS] = {0};
    Hidden hidden[ROOTS] = {0};
    Test t = {.seed = seed, .next_id = mix(seed) << 20 | 1, .thread_roots = thread_roots, .stack_roots = stack_roots, .global_roots = first ? global_roots : NULL, .hidden = hidden};
    __asm__ volatile("" : : "r"(stack_roots), "r"(hidden) : "memory");
    u64 checks = 0, most = 0;
    double worst = 0;
    for (u64 i = 0; i < steps; i++) {
        step(&t);
        if (!alone && rnd(&t, 50) == 0) exchange(&t);
        if (rnd(&t, 100000) < (steps < 100000 ? 400 : 60)) {
            if (alone) eer_gc_collect();
            check_all(&t);
            checks++;
            if (alone) {
                /* Old pointers on the stack may keep a few objects and all that they lead to. */
                size_t live = eer_gc_stats.live_bytes;
                if (live < t.reachable_bytes) FAIL("%zu bytes are reachable, but only %zu alive", t.reachable_bytes, live);
                double ratio = (double) (live - t.reachable_bytes) / (double) (t.reachable_bytes + 4 * MB);
                if (ratio > worst) worst = ratio;
            }
            if (t.reachable_bytes > most) most = t.reachable_bytes;
            if (t.reachable_bytes > 48 * MB) /* do not grow forever */
                for (u32 r = 0; r < ROOTS; r++) *random_root(&t) = (Slot) {0}, t.hidden[rnd(&t, ROOTS)].inside = NULL;
        }
    }
    check_all(&t);
    if (alone) printf("seed %llu: %llu checks, at most %.1f MB reachable, at most %.0f%% kept by mistake, ", (unsigned long long) seed, (unsigned long long) checks, (double) most / MB, worst * 100);
    if (alone && worst > 0.5) FAIL("too much garbage was kept");
    memset(thread_roots, 0, sizeof thread_roots);
    if (first) memset(global_roots, 0, sizeof global_roots);
    if (t.seen) munmap(t.seen, t.seen_size);
    free(t.todo);
}

typedef struct Job {
    u64 seed, steps;
} Job;

static void *thread_main(void *arg) {
    Job job = *(Job *) arg;
    eer_gc_register_thread(__builtin_frame_address(0));
    eer_gc_add_thread_roots(thread_roots, thread_roots + ROOTS);
    run(job.seed, job.steps, false, false);
    eer_gc_unregister_thread();
    return NULL;
}

static __attribute__((noinline)) void overwrite_stack(void) {
    volatile char junk[100000];
    for (size_t i = 0; i < sizeof junk; i++) junk[i] = 0;
}

int main(int argc, char **argv) {
    u64 seed = argc > 1 ? strtoull(argv[1], NULL, 10) : 1, steps = argc > 2 ? strtoull(argv[2], NULL, 10) : 200000;
    int count = argc > 3 ? atoi(argv[3]) : 0, lifetimes = argc > 4 ? atoi(argv[4]) : count;
    make_types();
    eer_gc_init();
    eer_gc_register_thread(__builtin_frame_address(0));
    eer_gc_add_roots(global_roots, global_roots + ROOTS);
    eer_gc_add_roots(mail, mail + 16);
    eer_gc_add_thread_roots(thread_roots, thread_roots + ROOTS);
    if (count == 0) {
        run(seed, steps, true, true);
    } else {
        pthread_t thread[64];
        Job job[64];
        for (int i = 0; i < count; i++) {
            job[i] = (Job) {seed * 1000 + (u64) i, steps};
            pthread_create(&thread[i], NULL, thread_main, &job[i]);
        }
        for (int i = count; i < lifetimes; i++) { /* replace threads as they end */
            pthread_join(thread[i % count], NULL);
            job[i % count] = (Job) {seed * 1000 + (u64) i, steps};
            pthread_create(&thread[i % count], NULL, thread_main, &job[i % count]);
            if (i % 3 == 0) eer_gc_collect();
        }
        run(seed * 7777, steps / 2, false, true);
        for (int i = 0; i < count; i++) pthread_join(thread[i], NULL);
        printf("seed %llu, %d threads: ", (unsigned long long) seed, lifetimes);
    }
    memset(mail, 0, sizeof mail);
    overwrite_stack();
    eer_gc_collect();
    eer_gc_collect();
    printf("%llu collections, %.2f MB left at the end\n", (unsigned long long) eer_gc_stats.collections, (double) eer_gc_stats.live_bytes / MB);
    if (eer_gc_stats.live_bytes > 8 * MB) FAIL("garbage was left");
    return 0;
}
