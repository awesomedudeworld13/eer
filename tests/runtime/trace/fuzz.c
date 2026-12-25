/* fuzz seconds program...: reads damaged copies of the line tables of real programs. It is compiled
 * with sanitizers, which stop it at any mistake. */

#include "../../../runtime/trace.c"
#include "check.h"

static u64 state = 88172645463325252;
static u64 chance(u64 n) { /* a random number below n */
    state ^= state << 13, state ^= state >> 7, state ^= state << 17;
    return state % n;
}

/* The copy ends where its memory ends, so that the sanitizer notices when too much is read. */
static DwarfBytes copy_of(DwarfBytes b, bool damaged) {
    size_t size = (size_t) (b.end - b.at);
    if (damaged && chance(6) == 0) size = chance(size + 1);
    u8 *copy = malloc(size + !size);
    memcpy(copy, b.at, size);
    for (u64 n = damaged ? chance(10) : 0; n > 0 && size > 0; n--) {
        static const u8 special[] = {0, 1, 0x7F, 0x80, 0xFF};
        size_t near_start = size < 150 ? size : 150; /* where the headers are */
        copy[chance(2) ? chance(near_start) : chance(size)] = chance(2) ? special[chance(5)] : (u8) chance(256);
    }
    return (DwarfBytes) {copy, copy + size};
}

static u64 rounds, found, inlined;
static f64 slowest;

static void look_up(const DwarfSections *s, u64 entry) {
    enum { N = 8 };
    void *addresses[N];
    EerPlaces places[N] = {0};
    for (i32 i = 0; i < N; i++) addresses[i] = (void *) (entry - 0x200 + chance(0x1800));
    f64 start = now();
    find_in_sections(s, 0, addresses, N, places);
    if (now() - start > slowest) slowest = now() - start;
    for (i32 i = 0; i < N; i++) {
        /* Reads the names, which must end inside of their section. */
        for (const EerPlace *p = places[i]; p->file; p++) {
            found += strlen(p->file) + 1 > 0;
            inlined += p > places[i];
            if (p->function) found += strlen(p->function) + 1 > 0;
            if (p->directory) found += strlen(p->directory) + 1 > 0;
        }
    }
    rounds++;
}

static void damage_sections(DwarfBytes file, u64 entry) {
    DwarfSections real = find_sections(file);
    u64 which = chance(4);
    DwarfSections s = {
        copy_of(real.lines, which == 0), copy_of(real.line_texts, chance(4) == 0), copy_of(real.texts, chance(4) == 0),
        copy_of(real.nodes, which == 1), copy_of(real.shapes, which == 2), copy_of(real.ranges, which == 3),
        copy_of(real.symbols, chance(4) == 0), copy_of(real.symbol_names, chance(4) == 0)};
    look_up(&s, entry);
    free((void *) s.lines.at), free((void *) s.line_texts.at), free((void *) s.texts.at);
    free((void *) s.nodes.at), free((void *) s.shapes.at), free((void *) s.ranges.at);
    free((void *) s.symbols.at), free((void *) s.symbol_names.at);
}

/* Damages the headers that say where the sections are. */
static void damage_file(DwarfBytes file, u64 entry) {
    DwarfBytes copy = copy_of(file, chance(2));
    size_t size = (size_t) (copy.end - copy.at), headers = size < 3000 ? size : 3000;
    for (u64 n = chance(6); n > 0 && size > 0; n--) ((u8 *) copy.end)[-(i64) chance(headers) - 1] = (u8) chance(256);
    DwarfSections s = find_sections(copy);
    look_up(&s, entry);
    free((void *) copy.at);
}

int main(int count, char **args) {
    f64 seconds = atof(args[1]);
    for (int i = 2; i < count; i++) {
        FILE *f = fopen(args[i], "rb");
        u8 *data = malloc(1 << 24);
        DwarfBytes file = {data, data + fread(data, 1, 1 << 24, f)};
        fclose(f);
        u64 entry = ((Elf64_Ehdr *) data)->e_entry;
        for (f64 end = now() + seconds; now() < end;) {
            for (i32 k = 0; k < 20; k++) damage_sections(file, entry);
            damage_file(file, entry);
        }
        free(data);
    }
    printf("  %lu damaged tables, %lu names read from them, %lu inlined calls, at most %.1f ms for one\n",
        rounds, found, inlined, slowest * 1e3);
    CHECK(found > rounds / 20, "hardly any names were found, so this does not test much");
    CHECK(slowest < 0.5, "too slow");
    return failures != 0;
}
