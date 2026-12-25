/* Prints random addresses of its own code and the places that eer_trace_find gives for them. */
#include "../../../runtime/trace.c"
#include <stdio.h>
#include <stdlib.h>
volatile long sink;
volatile int zero;
long big(void);
extern char __executable_start[], etext[];
int main(int count, char **args) {
    big();
    enum { N = 64 };
    void *addresses[N];
    EerPlaces places[N];
    for (i32 round = 0; round < atoi(args[1]) / N; round++) {
        for (i32 i = 0; i < N; i++) addresses[i] = __executable_start + 0x1000 + random() % (etext - __executable_start - 0x1000) + 1;
        eer_trace_find(addresses, N, places);
        for (i32 i = 0; i < N; i++) {
            printf("%#lx", (u64) addresses[i] - 1 - load_offset());
            for (const EerPlace *p = places[i]; p == places[i] || p->file; p++) printf(" %s:%d", p->file ? p->file : "??", p->line);
            printf("\n");
        }
    }
}
