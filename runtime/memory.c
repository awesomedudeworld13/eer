/* Memory for objects. For now it is handed out in order and never taken back. */

#include "internal.h"
#include <sys/mman.h>

#define CHUNK (1u << 20)

static char *next, *limit;

static void *allocate(size_t size) {
    size = (size + 15) & ~(size_t) 15;
    if (EER_UNLIKELY(size > (size_t) (limit - next))) {
        size_t chunk = size > CHUNK ? size : CHUNK;
        next = mmap(NULL, chunk, PROT_READ | PROT_WRITE, MAP_PRIVATE | MAP_ANONYMOUS, -1, 0);
        if (next == MAP_FAILED) {
            fflush(stdout);
            fputs("OutOfMemoryError\n", stderr);
            exit(1);
        }
        limit = next + chunk;
    }
    void *p = next;
    next += size;
    return p;
}

void *eer_new(const EerType *type, size_t size) {
    void *p = allocate(size);
    *(const EerType **) p = type;
    return p;
}

void *eer_new_array(const EerType *type, i64 length) {
    EerArray *a = allocate(sizeof(EerArray) + (size_t) length * type->elem_size);
    a->type = type;
    a->length = length;
    return a;
}

void eer_gc_add_roots(void *start, void *end) {}
