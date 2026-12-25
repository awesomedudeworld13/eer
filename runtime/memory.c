/* Memory for objects. For now it is handed out in order and never taken back. */

#include "internal.h"
#include <sys/mman.h>

#define CHUNK (1u << 20)

static char *next, *limit;

void *eer_alloc(size_t size) {
    size = (size + 15) & ~(size_t) 15;
    if (EER_UNLIKELY(size > (size_t) (limit - next))) {
        size_t chunk = size > CHUNK ? size : CHUNK;
        next = mmap(NULL, chunk, PROT_READ | PROT_WRITE, MAP_PRIVATE | MAP_ANONYMOUS, -1, 0);
        if (next == MAP_FAILED) {
            fflush(stdout);
            fputs("out of memory\n", stderr);
            exit(1);
        }
        limit = next + chunk;
    }
    void *p = next;
    next += size;
    return p;
}
