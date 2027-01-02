/* Strings. */

#include "internal.h"
#ifdef __SSE2__
#include <emmintrin.h>
#endif

EerString *eer_string_alloc(i32 size, i32 length) {
    /* Text that is not ASCII has room for a mark and a table at the end, see `mark_of`. */
    size_t extra = size == length ? 1 : EER_MARK_SIZE + (size_t) size / 16;
    EerString *s = eer_new(&eer_string_type, sizeof(EerString) + (size_t) size + extra);
    s->lens = EER_LENS(length, size);
    return s;
}

/* How many of eight bytes are the first of a character. All others look like 10xxxxxx. */
static i32 count_starts(const u8 *p) {
    u64 x;
    memcpy(&x, p, 8);
    x = (~x >> 7 | x >> 6) & 0x0101010101010101ull;
    return (i32) (x * 0x0101010101010101ull >> 56);
}

static i32 count_chars(const u8 *s, i32 size) {
    i32 n = 0, i = 0;
    for (; i + 8 <= size; i += 8) n += count_starts(s + i);
    for (; i < size; i++) n += (s[i] & 0xC0) != 0x80;
    return n;
}

static bool is_digit(u8 c) { return c >= '0' && c <= '9'; }

/* How many bytes the character that starts with this byte has. */
static i32 char_size(u8 first) { return first < 0x80 ? 1 : first < 0xE0 ? 2 : first < 0xF0 ? 3 : 4; }

static u32 decode(const u8 *p) {
    switch (char_size(*p)) {
        case 1: return p[0];
        case 2: return (u32) (p[0] & 0x1F) << 6 | (p[1] & 0x3F);
        case 3: return (u32) (p[0] & 0x0F) << 12 | (u32) (p[1] & 0x3F) << 6 | (p[2] & 0x3F);
        default:
            return (u32) (p[0] & 0x07) << 18 | (u32) (p[1] & 0x3F) << 12 | (u32) (p[2] & 0x3F) << 6 |
                   (p[3] & 0x3F);
    }
}

/* Goes from the start of one character over `count` others. */
static const u8 *skip_chars(const u8 *p, const u8 *end, i32 count) {
    while (count >= 8 && end - p >= 8) {
        count -= count_starts(p);
        p += 8;
    }
    /* This may be in the middle of a character, whose start is counted already. */
    while (p < end && (*p & 0xC0) == 0x80) p++;
    while (count-- > 0 && p < end) p += char_size(*p);
    return p < end ? p : end;
}

static const u8 *skip_back(const u8 *p, const u8 *start, i32 count) {
    const u8 *end = p;
    while (count >= 8 && p - start >= 8) {
        p -= 8;
        count -= count_starts(p);
    }
    while (count > 0 && p > start) count -= (*--p & 0xC0) != 0x80;
    /* The last step of eight bytes may have ended in a character that does not count. */
    while (p < end && (*p & 0xC0) == 0x80) p++;
    return p;
}

/* The last place of a byte before `end`, or NULL. */
static const u8 *last_byte(const u8 *start, const u8 *end, u8 c) {
    while (end > start) {
        if (*--end == c) return end;
    }
    return NULL;
}

EerString *eer_string_of(const char *utf8, i32 size) {
    EerString *s = eer_string_alloc(size, count_chars((const u8 *) utf8, size));
    memcpy(s->data, utf8, (size_t) size);
    return s;
}

EerString *eer_string_from(const char *utf8) { return eer_string_of(utf8, (i32) strlen(utf8)); }

i32 eer_utf8_encode(char *out, u32 c) {
    if (c < 0x80) {
        out[0] = (char) c;
        return 1;
    }
    if (c < 0x800) {
        out[0] = (char) (0xC0 | c >> 6);
        out[1] = (char) (0x80 | (c & 0x3F));
        return 2;
    }
    if (c < 0x10000) {
        out[0] = (char) (0xE0 | c >> 12);
        out[1] = (char) (0x80 | (c >> 6 & 0x3F));
        out[2] = (char) (0x80 | (c & 0x3F));
        return 3;
    }
    if (c > 0x10FFFF) return eer_utf8_encode(out, 0xFFFD);
    out[0] = (char) (0xF0 | c >> 18);
    out[1] = (char) (0x80 | (c >> 12 & 0x3F));
    out[2] = (char) (0x80 | (c >> 6 & 0x3F));
    out[3] = (char) (0x80 | (c & 0x3F));
    return 4;
}

bool eer_string_equals_slow(const EerString *a, const EerString *b) {
    return memcmp(a->data, b->data, (size_t) eer_string_size(a)) == 0;
}

/* ----- text of any value ----- */

typedef struct Text {
    const char *data;
    i32 size;
    i32 length;
    char buffer[EER_NUMBER_MAX];
} Text;

static void text_of(Text *t, const EerPart *p) {
    t->data = t->buffer;
    switch (p->kind) {
        case EER_BOOL:
            t->data = p->v.l ? "true" : "false";
            t->size = p->v.l ? 4 : 5;
            break;
        case EER_CHAR:
            t->size = eer_utf8_encode(t->buffer, (u32) p->v.l);
            t->length = 1;
            return;
        case EER_LONG: t->size = eer_format_i64(t->buffer, p->v.l); break;
        case EER_ULONG: t->size = eer_format_u64(t->buffer, p->v.u); break;
        case EER_FLOAT: t->size = eer_format_f32(t->buffer, p->v.f); break;
        case EER_DOUBLE: t->size = eer_format_f64(t->buffer, p->v.d); break;
        case EER_STRING:
            if (p->v.s) {
                t->data = (const char *) p->v.s->data;
                t->size = eer_string_size(p->v.s);
                t->length = eer_string_length(p->v.s);
                return;
            }
            t->data = "null";
            t->size = 4;
            break;
    }
    t->length = t->size;
}

static void copy(void *to, const void *from, i32 size) {
    if (size <= 16) eer_copy_short(to, from, (size_t) size);
    else memcpy(to, from, (size_t) size);
}

EerString *eer_concat(const EerPart *parts, i32 n) {
    /* Short text of strings and whole numbers is put together here first. */
    char line[128];
    i32 at = 0, chars = 0, done = 0;
    for (; done < n; done++) {
        const EerPart *p = &parts[done];
        if (p->kind == EER_STRING && p->v.s) {
            i32 more = eer_string_size(p->v.s);
            if (more > (i32) sizeof line - at) break;
            copy(line + at, p->v.s->data, more);
            at += more;
            chars += eer_string_length(p->v.s);
        } else if (p->kind == EER_LONG && at <= (i32) sizeof line - EER_NUMBER_MAX) {
            i32 more = eer_format_i64(line + at, p->v.l);
            at += more;
            chars += more;
        } else {
            break;
        }
    }
    if (done == n) {
        EerString *s = eer_string_alloc(at, chars);
        copy(s->data, line, at);
        return s;
    }

    Text few[8];
    if (n > 8) eer_stack_probe();
    Text *texts = n <= 8 ? few : malloc(sizeof(Text) * (size_t) n);
    i64 size = 0, length = 0;
    for (i32 i = 0; i < n; i++) {
        text_of(&texts[i], &parts[i]);
        size += texts[i].size;
        length += texts[i].length;
    }
    EerString *s = eer_string_alloc((i32) size, (i32) length);
    u8 *out = s->data;
    for (i32 i = 0; i < n; i++) {
        memcpy(out, texts[i].data, (size_t) texts[i].size);
        out += texts[i].size;
    }
    if (texts != few) free(texts);
    return s;
}

#ifdef _WIN32
#include <io.h>
#define flockfile _lock_file
#define fwrite_unlocked fwrite
#define putc_unlocked putc
/* There are no buffers that end with a line, so what goes to a terminal is written here. */
static void funlockfile(FILE *f) {
    static int is_shown = -1;
    if (is_shown < 0) is_shown = _isatty(1) != 0;
    if (is_shown && f == stdout) fflush(f);
    _unlock_file(f);
}
#endif

void eer_print(const EerPart *parts, i32 n, const EerString *sep, const EerString *end) {
    eer_stack_probe(); /* an exception while the output is locked would do harm */
    flockfile(stdout);
    for (i32 i = 0; i < n; i++) {
        if (i > 0) {
            if (sep) fwrite_unlocked(sep->data, 1, (size_t) eer_string_size(sep), stdout);
            else putc_unlocked(' ', stdout);
        }
        Text t;
        text_of(&t, &parts[i]);
        fwrite_unlocked(t.data, 1, (size_t) t.size, stdout);
    }
    if (end) fwrite_unlocked(end->data, 1, (size_t) eer_string_size(end), stdout);
    else putc_unlocked('\n', stdout);
    funlockfile(stdout);
}

static void write_part(i32 file, EerPart part, bool line) {
    eer_stack_probe();
    FILE *f = file == 2 ? stderr : stdout;
    Text t;
    text_of(&t, &part);
    flockfile(f);
    fwrite_unlocked(t.data, 1, (size_t) t.size, f);
    if (line) putc_unlocked('\n', f);
    funlockfile(f);
}

void eer_write_text(i32 file, const EerString *s, bool line) {
    write_part(file, (EerPart) EER_PART_STRING(s), line);
}
void eer_write_long(i32 file, i64 v, bool line) { write_part(file, (EerPart) EER_PART_LONG(v), line); }
void eer_write_double(i32 file, f64 v, bool line) { write_part(file, (EerPart) EER_PART_DOUBLE(v), line); }
void eer_flush(i32 file) { fflush(file == 2 ? stderr : stdout); }
bool eer_is_terminal(i32 file) { return isatty(file) != 0; }

/* ----- characters and parts of a string ----- */

static bool is_ascii(const EerString *s) { return eer_string_size(s) == eer_string_length(s); }

/* Programs go through a text character by character, and finding one means counting those before
 * it. So a string remembers where the last one was: the index in the upper half, the byte in the
 * lower half. Two threads can write at the same time, but each value fits together in itself.
 *
 * Programs that jump around in a longer text need more than that: a table behind the mark says where
 * every 64th character starts. It is made when it is used first; until then its first number is 0. */
static u64 *mark_of(const EerString *s) {
    return (u64 *) (((uintptr_t) s->data + (u32) eer_string_size(s) + 8) & ~(uintptr_t) 7);
}

static i32 look_up(const EerString *s, i32 i) {
    i32 *table = (i32 *) (mark_of(s) + 1);
    const u8 *end = s->data + eer_string_size(s);
    if (!__atomic_load_n(table, __ATOMIC_ACQUIRE)) {
        /* Two threads would write the same numbers. */
        const u8 *p = s->data;
        for (i32 k = 1; k <= eer_string_length(s) / 64; k++) {
            p = skip_chars(p, end, 64);
            __atomic_store_n(&table[k], (i32) (p - s->data), __ATOMIC_RELAXED);
        }
        __atomic_store_n(table, 1, __ATOMIC_RELEASE);
    }
    i32 at = i < 64 ? 0 : __atomic_load_n(&table[i / 64], __ATOMIC_RELAXED);
    return (i32) (skip_chars(s->data + at, end, i % 64) - s->data);
}

/* Where character `i` starts. */
static i32 byte_at(const EerString *s, i32 i) {
    if (is_ascii(s)) return i;
    u64 *mark = mark_of(s), last = __atomic_load_n(mark, __ATOMIC_RELAXED);
    i32 index = (i32) (last >> 32), length = eer_string_length(s);
    const u8 *p = s->data + (u32) last, *end = s->data + eer_string_size(s);
    if (i > index + 256 || i < index - 256) index = i, p = s->data + look_up(s, i);
    else if (i < index / 2) index = 0, p = s->data;
    else if (i > index + (length - index) / 2) index = length, p = end;
    p = i >= index ? skip_chars(p, end, i - index) : skip_back(p, s->data, index - i);
    i32 at = (i32) (p - s->data);
    __atomic_store_n(mark, (u64) (u32) i << 32 | (u32) at, __ATOMIC_RELAXED);
    return at;
}

/* Which character starts at byte `at`. */
static i32 char_index(const EerString *s, i32 at) {
    if (is_ascii(s)) return at;
    u64 *mark = mark_of(s), last = __atomic_load_n(mark, __ATOMIC_RELAXED);
    i32 index = (i32) (last >> 32), from = (i32) last;
    if (at >= from) index += count_chars(s->data + from, at - from);
    else if (at > from / 2) index -= count_chars(s->data + at, from - at);
    else index = count_chars(s->data, at);
    __atomic_store_n(mark, (u64) (u32) index << 32 | (u32) at, __ATOMIC_RELAXED);
    return index;
}

u32 eer_string_char_at(const EerString *s, i32 i) {
    if ((u32) i >= (u32) eer_string_length(s)) eer_fail_position(i, eer_string_length(s));
    return decode(s->data + byte_at(s, i));
}

EerString *eer_String_slice(const EerString *s, i32 from, i32 to) {
    i32 length = eer_string_length(s);
    if (from < 0 || to > length || from > to) {
        eer_fail_range(from, to, length);
    }
    if (from == 0 && to == length) return (EerString *) s;
    i32 start = byte_at(s, from), end = byte_at(s, to);
    EerString *part = eer_string_alloc(end - start, to - from);
    if (end - start <= 16) {
        eer_copy_short(part->data, s->data + start, (size_t) (end - start));
    } else {
        memcpy(part->data, s->data + start, (size_t) (end - start));
    }
    return part;
}

/* ----- comparing and searching ----- */

/* The same as in Java, which counts characters above U+FFFF as two. */
i32 eer_String_hashCode(EerString *s) {
    if (s->hash) return s->hash;
    u32 h = 0;
    i32 size = eer_string_size(s);
    if (is_ascii(s)) {
        const u8 *p = s->data;
        i32 i = 0;
        /* Four at a time, since each step has to wait for the one before. */
        for (; i + 4 <= size; i += 4) {
            h = h * (31 * 31 * 31 * 31) + (p[i] * (31 * 31 * 31u) + p[i + 1] * (31 * 31u) + p[i + 2] * 31u + p[i + 3]);
        }
        for (; i < size; i++) h = h * 31 + p[i];
    } else {
        for (i32 i = 0; i < size; i += char_size(s->data[i])) {
            u32 c = decode(s->data + i);
            if (c >= 0x10000) {
                h = h * 31 + (0xD800 + ((c - 0x10000) >> 10));
                c = 0xDC00 + ((c - 0x10000) & 0x3FF);
            }
            h = h * 31 + c;
        }
    }
    s->hash = (i32) h;
    return (i32) h;
}

i32 eer_String_compareTo(const EerString *a, const EerString *b) {
    i32 an = eer_string_size(a), bn = eer_string_size(b), n = an < bn ? an : bn, i = 0;
    while (i < n && a->data[i] == b->data[i]) i++;
    if (i == n) return eer_string_length(a) - eer_string_length(b);
    while ((a->data[i] & 0xC0) == 0x80) i--; /* back to the start of the character */
    return (i32) decode(a->data + i) - (i32) decode(b->data + i);
}

/* Like `memmem`, for a `part` that is not empty. This looks for places where both the first and the
 * last byte fit, 16 at a time. If that misleads it too often, `memmem` goes on, which is ready for the
 * worst case. */
static const u8 *find_bytes(const u8 *start, const u8 *end, const u8 *part, i32 size) {
    if (end - start < size) return NULL;
    const u8 *last = end - size; /* the last place where it can be */
    u8 a = part[0], z = part[size - 1];
#ifdef __SSE2__
    __m128i as = _mm_set1_epi8((char) a), zs = _mm_set1_epi8((char) z);
    if (last - start < 15) {
        /* Reading beyond the end does no harm as long as it stays in the same page of memory. */
        const u8 *ends = start + size - 1;
        if (((uintptr_t) start & 4095) <= 4080 && ((uintptr_t) ends & 4095) <= 4080) {
            __m128i x = _mm_loadu_si128((const __m128i *) start), y = _mm_loadu_si128((const __m128i *) ends);
            u32 fits = (u32) _mm_movemask_epi8(_mm_and_si128(_mm_cmpeq_epi8(x, as), _mm_cmpeq_epi8(y, zs)));
            for (fits &= (2u << (last - start)) - 1; fits; fits &= fits - 1) {
                const u8 *at = start + __builtin_ctz(fits);
                if (size <= 2 || !memcmp(at + 1, part + 1, (size_t) size - 2)) return at;
            }
            return NULL;
        }
    } else {
        i32 misses = 0;
        for (const u8 *p = start;; p += 16) {
            /* The last 16 places can overlap with the ones before. */
            if (last - p < 15) p = last - 15;
            __m128i x = _mm_loadu_si128((const __m128i *) p), y = _mm_loadu_si128((const __m128i *) (p + size - 1));
            u32 fits = (u32) _mm_movemask_epi8(_mm_and_si128(_mm_cmpeq_epi8(x, as), _mm_cmpeq_epi8(y, zs)));
            for (; fits; fits &= fits - 1) {
                const u8 *at = p + __builtin_ctz(fits);
                if (size <= 2 || !memcmp(at + 1, part + 1, (size_t) size - 2)) return at;
                if (++misses > 64 + (at - start) / 16) return memmem(p, (size_t) (end - p), part, (size_t) size);
            }
            if (last - p <= 15) return NULL;
        }
    }
#else
    if (last - start >= 64) return memmem(start, (size_t) (end - start), part, (size_t) size);
#endif
    for (const u8 *p = start; p <= last; p++) {
        if (*p == a && p[size - 1] == z && (size <= 2 || !memcmp(p + 1, part + 1, (size_t) size - 2))) return p;
    }
    return NULL;
}

i32 eer_String_find(const EerString *s, const EerString *part, i32 from) {
    i32 length = eer_string_length(s), size = eer_string_size(part);
    if (from < 0) from = 0;
    if (from > length) from = length;
    if (size == 0) return from;
    if (size > eer_string_size(s)) return -1;
    i32 start = byte_at(s, from);
    const u8 *at = find_bytes(s->data + start, s->data + eer_string_size(s), part->data, size);
    return at ? char_index(s, (i32) (at - s->data)) : -1;
}

i32 eer_String_findLast(const EerString *s, const EerString *part, i32 from) {
    i32 size = eer_string_size(part), last = eer_string_length(s) - eer_string_length(part);
    if (from > last) from = last;
    if (from < 0) return -1;
    for (const u8 *p = s->data + byte_at(s, from);; p--) {
        if (size) p = last_byte(s->data, p + 1, *part->data);
        if (!p) return -1;
        if (memcmp(p, part->data, (size_t) size) == 0) return char_index(s, (i32) (p - s->data));
        if (p == s->data) return -1;
    }
}

i32 eer_String_findChar(const EerString *s, u32 c, i32 from) {
    i32 length = eer_string_length(s);
    if (from < 0) from = 0;
    if (from >= length || (c >= 128 && is_ascii(s))) return -1;
    char text[4];
    const u8 *start = s->data + byte_at(s, from), *end = s->data + eer_string_size(s);
    i32 size = eer_utf8_encode(text, c);
    const u8 *at = size == 1 ? memchr(start, (i32) c, (size_t) (end - start))
        : memmem(start, (size_t) (end - start), text, (size_t) size);
    return at ? char_index(s, (i32) (at - s->data)) : -1;
}

i32 eer_String_findLastChar(const EerString *s, u32 c, i32 from) {
    i32 length = eer_string_length(s);
    if (from >= length) from = length - 1;
    if (from < 0 || (c >= 128 && is_ascii(s))) return -1;
    char text[4];
    i32 size = eer_utf8_encode(text, c);
    for (const u8 *p = s->data + byte_at(s, from) + 1; (p = last_byte(s->data, p, (u8) *text));) {
        if (memcmp(p, text, (size_t) size) == 0) return char_index(s, (i32) (p - s->data));
    }
    return -1;
}

bool eer_String_hasAt(const EerString *s, const EerString *part, i32 at) {
    if (at < 0 || at > eer_string_length(s) - eer_string_length(part)) return false;
    i32 start = byte_at(s, at), size = eer_string_size(part);
    return size <= eer_string_size(s) - start && memcmp(s->data + start, part->data, (size_t) size) == 0;
}

bool eer_String_endsWith(const EerString *s, const EerString *end) {
    i32 size = eer_string_size(end), start = eer_string_size(s) - size;
    return start >= 0 && memcmp(s->data + start, end->data, (size_t) size) == 0;
}

/* ----- changing a string ----- */

EerString *eer_String_replaceAllText(const EerString *s, const EerString *from, const EerString *to) {
    i32 size = eer_string_size(s), from_size = eer_string_size(from), to_size = eer_string_size(to);
    if (from_size == 0) return (EerString *) s;
    i32 count = 0;
    const u8 *end = s->data + size, *p = s->data, *at;
    while ((at = find_bytes(p, end, from->data, from_size))) {
        count++;
        p = at + from_size;
    }
    if (!count) return (EerString *) s;
    EerString *out = eer_string_alloc(size + count * (to_size - from_size),
        eer_string_length(s) + count * (eer_string_length(to) - eer_string_length(from)));
    u8 *q = out->data;
    p = s->data;
    while ((at = find_bytes(p, end, from->data, from_size))) {
        memcpy(q, p, (size_t) (at - p));
        q += at - p;
        memcpy(q, to->data, (size_t) to_size);
        q += to_size;
        p = at + from_size;
    }
    memcpy(q, p, (size_t) (end - p));
    return out;
}

/* `replace` for single characters. */
EerString *eer_String_swap(const EerString *s, u32 from, u32 to) {
    i32 first = eer_String_findChar(s, from, 0), size = eer_string_size(s);
    if (first < 0 || from == to) return (EerString *) s;
    if (from >= 128 || to >= 128) return eer_String_replaceAllText(s, eer_Text_ofChar(from), eer_Text_ofChar(to));
    EerString *out = eer_string_alloc(size, eer_string_length(s));
    for (i32 i = 0; i < size; i++) out->data[i] = s->data[i] == from ? (u8) to : s->data[i];
    return out;
}

static bool is_space(u32 c) {
    if (c < 128) return c == ' ' || (c >= 9 && c <= 13) || (c >= 28 && c <= 31);
    i32 type = eer_char_type(c);
    return type >= 12 && type <= 14 && c != 0xA0 && c != 0x2007 && c != 0x202F;
}

/* Without the spaces at the start (`sides & 1`) and at the end (`sides & 2`). In `trim` everything
 * up to U+0020 is a space, otherwise what `Character.isWhitespace` says. */
EerString *eer_String_strip(const EerString *s, i32 sides, bool trim) {
    const u8 *p = s->data, *end = p + eer_string_size(s);
    while (sides & 1 && p < end && (trim ? *p <= ' ' : is_space(decode(p)))) p += char_size(*p);
    while (sides & 2 && end > p) {
        const u8 *last = end - 1;
        while ((*last & 0xC0) == 0x80) last--;
        if (!(trim ? *last <= ' ' : is_space(decode(last)))) break;
        end = last;
    }
    if (end - p == eer_string_size(s)) return (EerString *) s;
    if (is_ascii(s)) {
        EerString *part = eer_string_alloc((i32) (end - p), (i32) (end - p));
        memcpy(part->data, p, (size_t) (end - p));
        return part;
    }
    return eer_string_of((const char *) p, (i32) (end - p));
}

bool eer_String_isBlank(const EerString *s) {
    const u8 *p = s->data, *end = p + eer_string_size(s);
    while (p < end && is_space(decode(p))) p += char_size(*p);
    return p == end;
}

/* The next character that ends a line, or the end of the text. */
i32 eer_String_findLineEnd(const EerString *s, i32 from) {
    const u8 *p = s->data + byte_at(s, from), *end = s->data + eer_string_size(s);
    while (p < end && *p != '\n' && *p != '\r') p++;
    return char_index(s, (i32) (p - s->data));
}

EerString *eer_String_times(const EerString *s, i32 count) {
    size_t size = (size_t) eer_string_size(s);
    EerString *out = eer_string_alloc((i32) size * count, eer_string_length(s) * count);
    if (size == 1) memset(out->data, s->data[0], (size_t) count);
    else for (i32 i = 0; i < count; i++) memcpy(out->data + (size_t) i * size, s->data, size);
    return out;
}

/* ----- text as an array of characters or bytes ----- */

/* Copies characters into a `char[]`. The caller has checked the indexes. */
void eer_String_copyChars(const EerString *s, i32 from, i32 to, void *chars, i32 at) {
    u32 *out = (u32 *) EER_DATA(chars) + at;
    const u8 *p = s->data + byte_at(s, from);
    if (is_ascii(s)) {
        for (i32 i = 0; i < to - from; i++) out[i] = p[i];
    } else {
        for (i32 i = 0; i < to - from; i++, p += char_size(*p)) out[i] = decode(p);
    }
}

EerString *eer_String_ofChars(const void *chars, i32 from, i32 count) {
    const u32 *in = (const u32 *) EER_DATA(chars) + from;
    u32 all = 0;
    for (i32 i = 0; i < count; i++) all |= in[i];
    i64 size = all < 0x80 ? count : 0;
    for (i32 i = 0; i < count && all >= 0x80; i++) size += in[i] < 0x80 ? 1 : in[i] < 0x800 ? 2 : in[i] < 0x10000 || in[i] > 0x10FFFF ? 3 : 4;
    if (size > INT32_MAX) eer_fail_size(INT32_MIN);
    EerString *s = eer_string_alloc((i32) size, count);
    u8 *out = s->data;
    if (size == count) {
        for (i32 i = 0; i < count; i++) out[i] = (u8) in[i];
        return s;
    }
    const u8 *end = out + size;
    for (i32 i = 0; i < count; i++) {
        char text[4];
        i32 more = eer_utf8_encode(text, in[i]);
        if (EER_UNLIKELY(more > end - out)) break;
        for (i32 k = 0; k < more; k++) *out++ = (u8) text[k];
    }
    if (EER_UNLIKELY(out < end)) {
        /* Another thread has changed the array in the meantime. */
        memset(out, ' ', (size_t) (end - out));
    }
    return s;
}

/* Part of an array that comes from a StringBuilder. Threads that change one at the same time can
 * mix up its fields, so the numbers may not fit the array. */
static void *part_of(const void *bytes, i32 at, i64 count) {
    i32 length = EER_LENGTH(bytes);
    if (EER_UNLIKELY(at < 0 || count < 0 || at + count > length)) {
        eer_fail_range(at, (i32) (at + count), length);
    }
    return (u8 *) EER_DATA(bytes) + at;
}

/* How many bytes at `p` are a correct character. If they are none, a negative number says how
 * many belong to the mistake. */
static i32 check_char(const u8 *p, const u8 *end) {
    u8 c = *p;
    if (c < 0x80) return 1;
    i32 size = c >= 0xC2 && c < 0xE0 ? 2 : c >= 0xE0 && c < 0xF0 ? 3 : c >= 0xF0 && c < 0xF5 ? 4 : 0;
    if (!size) return -1;
    /* The second byte must not make the number too small, too large or a surrogate. */
    u8 low = c == 0xE0 ? 0xA0 : c == 0xF0 ? 0x90 : 0x80, high = c == 0xF4 ? 0x90 : 0xC0;
    for (i32 i = 1; i < size; i++) {
        if (p + i >= end || p[i] < low || p[i] >= high) return -i;
        low = 0x80;
        high = 0xC0;
    }
    if (c == 0xED && p[1] >= 0xA0) return -3;
    return size;
}

/* Replaces bytes that are no UTF-8 by U+FFFD, as Java does. Half a pair of UTF-16 is only correct
 * in text that the program itself has made. */
static EerString *corrected(EerString *text, bool from_outside) {
    i32 size = eer_string_size(text);
    const u8 *start = text->data, *end = start + size, *p = start;
    i32 more = 0;
    bool is_correct = true;
    while (p < end) {
        if (end - p >= 8) {
            u64 x;
            memcpy(&x, p, 8);
            if (!(x & 0x8080808080808080ull)) {
                p += 8;
                continue;
            }
        }
        i32 n = check_char(p, end);
        if (n == -3 && !from_outside && *p == 0xED) n = 3;
        p += n > 0 ? n : -n;
        if (n < 0) {
            is_correct = false;
            more += 3 + n;
        }
    }
    if (is_correct) return text;
    size += more;
    EerString *s = eer_string_alloc(size, -1);
    u8 *out = s->data;
    for (p = start; p < end;) {
        i32 n = check_char(p, end);
        if (n == -3 && !from_outside && *p == 0xED) n = 3;
        if (n > 0) memcpy(out, p, (size_t) n);
        else memcpy(out, "\xEF\xBF\xBD", 3);
        out += n > 0 ? n : 3;
        p += n > 0 ? n : -n;
    }
    s->lens = EER_LENS(count_chars(s->data, size), size);
    EER_KEEP_ALIVE(text);
    return s;
}

EerString *eer_string_checked(const char *utf8, i32 size) { return corrected(eer_string_of(utf8, size), true); }

EerString *eer_String_fromBytes(const void *bytes, i32 from, i32 to) {
    EerString *s = eer_string_of(part_of(bytes, from, (i64) to - from), to - from);
    if (EER_LIKELY(is_ascii(s))) return s;
    /* Another thread may have changed the bytes while they were counted and copied. */
    s->lens = EER_LENS(count_chars(s->data, to - from), to - from);
    return corrected(s, false);
}

EerString *eer_String_fromOutside(const void *bytes, i32 from, i32 to) {
    return eer_string_checked((const char *) EER_DATA(bytes) + from, to - from);
}

/* The bytes of a StringBuilder: where character `index` of `count` starts. `mark` is another place
 * that is known already, with the character in its upper half and the byte in its lower half. */
i32 eer_bytes_position(const void *bytes, i32 size, i32 count, i32 index, i64 mark) {
    const u8 *start = part_of(bytes, 0, size), *end = start + size, *p = start + (u32) mark;
    i32 known = (i32) (mark >> 32);
    if (index < known / 2) known = 0, p = start;
    else if (index > known + (count - known) / 2) known = count, p = end;
    return (i32) ((index >= known ? skip_chars(p, end, index - known) : skip_back(p, start, known - index)) - start);
}

u32 eer_bytes_decode(const void *bytes, i32 at) {
    const u8 *p = part_of(bytes, at, 1);
    u8 text[4] = {0};
    i32 rest = EER_LENGTH(bytes) - at;
    memcpy(text, p, (size_t) (rest < 4 ? rest : 4));
    return decode(text);
}

/* Puts characters into the opposite order. */
void eer_bytes_reverse(void *bytes, i32 size, bool ascii) {
    u8 *a = part_of(bytes, 0, size), *b = a + size - 1;
    for (; b - a >= 15; a += 8, b -= 8) {
        u64 first, last;
        memcpy(&first, a, 8);
        memcpy(&last, b - 7, 8);
        first = __builtin_bswap64(first);
        last = __builtin_bswap64(last);
        memcpy(a, &last, 8);
        memcpy(b - 7, &first, 8);
    }
    for (; a < b; a++, b--) {
        u8 c = *a;
        *a = *b;
        *b = c;
    }
    if (ascii) return;
    /* Now the bytes of each character are in the wrong order. */
    for (u8 *p = EER_DATA(bytes), *end = p + size; p < end;) {
        u8 *first = p;
        while (p < end - 1 && (*p & 0xC0) == 0x80) p++;
        for (u8 *q = p++; first < q; first++, q--) {
            u8 c = *first;
            *first = *q;
            *q = c;
        }
    }
}

i32 eer_bytes_find(const void *bytes, i32 size, i32 from, const EerString *part) {
    const u8 *start = part_of(bytes, 0, size);
    if (from < 0 || from > size) return -1;
    if (!eer_string_size(part)) return from;
    const u8 *at = find_bytes(start + from, start + size, part->data, eer_string_size(part));
    return at ? (i32) (at - start) : -1;
}

bool eer_bytes_same(const void *a, i32 size, const void *b, i32 other_size) {
    return size == other_size && !memcmp(part_of(a, 0, size), part_of(b, 0, size), (size_t) size);
}

bool eer_bytes_are(const void *bytes, i32 size, const EerString *text) {
    return size == eer_string_size(text) && !memcmp(part_of(bytes, 0, size), text->data, (size_t) size);
}

/* The hash code of ASCII text. */
i32 eer_bytes_hash(const void *bytes, i32 size) {
    const u8 *p = part_of(bytes, 0, size);
    u32 h = 0;
    for (i32 i = 0; i < size; i++) h = 31 * h + p[i];
    return (i32) h;
}

/* The last place at `from` or before. */
i32 eer_bytes_findLast(const void *bytes, i32 size, i32 from, const EerString *part) {
    const u8 *start = part_of(bytes, 0, size);
    i32 length = eer_string_size(part);
    if (from > size - length) from = size - length;
    while (from >= 0 && memcmp(start + from, part->data, (size_t) length)) from--;
    return from < 0 ? -1 : from;
}

void eer_string_copy_bytes(const EerString *s, void *to, i32 at) {
    i32 size = eer_string_size(s);
    memcpy(part_of(to, at, size), s->data, (size_t) size);
}

void eer_String_copyPart(const EerString *s, i32 from, i32 to, void *bytes, i32 at) {
    memcpy(part_of(bytes, at, (i64) to - from), s->data + from, (size_t) (to - from));
}

i32 eer_String_countChars(const void *bytes, i32 from, i32 to) {
    return count_chars(part_of(bytes, from, (i64) to - from), to - from);
}

/* The builder has made room for the longest text that these can give. */
i32 eer_char_encode(void *to, i32 at, u32 c) { return eer_utf8_encode(part_of(to, at, 4), c); }
i32 eer_long_encode(void *to, i32 at, i64 v) { return eer_format_i64(part_of(to, at, 20), v); }
i32 eer_ulong_encode(void *to, i32 at, u64 v) { return eer_format_u64(part_of(to, at, 20), v); }
i32 eer_double_encode(void *to, i32 at, f64 v) { return eer_format_f64(part_of(to, at, 24), v); }
i32 eer_float_encode(void *to, i32 at, f32 v) { return eer_format_f32(part_of(to, at, 24), v); }

void eer_write_bytes(i32 file, const void *bytes, i32 size) {
    fwrite(part_of(bytes, 0, size), 1, (size_t) size, file == 2 ? stderr : stdout);
}

void eer_write_part(i32 file, const void *bytes, i32 from, i32 size) {
    fwrite(part_of(bytes, from, size), 1, (size_t) size, file == 2 ? stderr : stdout);
}

/* ----- numbers as text ----- */

EerString *eer_Text_ofLong(i64 v) {
    char text[EER_NUMBER_MAX];
    return eer_string_of(text, eer_format_i64(text, v));
}
EerString *eer_Text_ofULong(u64 v) {
    char text[EER_NUMBER_MAX];
    return eer_string_of(text, eer_format_u64(text, v));
}
EerString *eer_Text_ofDouble(f64 v) {
    char text[EER_NUMBER_MAX];
    return eer_string_of(text, eer_format_f64(text, v));
}
EerString *eer_Text_ofFloat(f32 v) {
    char text[EER_NUMBER_MAX];
    return eer_string_of(text, eer_format_f32(text, v));
}
EerString *eer_Text_ofHexDouble(f64 v) {
    char text[EER_NUMBER_MAX];
    return eer_string_of(text, eer_format_hex(text, v));
}
EerString *eer_Text_ofChar(u32 c) {
    char text[4];
    return eer_string_of(text, eer_utf8_encode(text, c));
}
EerString *eer_Text_inBase(u64 v, i32 base) {
    char text[64];
    i32 at = 64;
    if ((base & (base - 1)) == 0) {
        /* A power of 2: every digit is a few bits. */
        i32 bits = __builtin_ctz((u32) base);
        do {
            text[--at] = "0123456789abcdefghijklmnopqrstuvwxyz"[v & (u64) (base - 1)];
            v >>= bits;
        } while (v);
        return eer_string_of(text + at, 64 - at);
    }
    do {
        text[--at] = "0123456789abcdefghijklmnopqrstuvwxyz"[v % (u64) base];
        v /= (u64) base;
    } while (v);
    return eer_string_of(text + at, 64 - at);
}

/* Finds the number in a text, with spaces around it allowed. C accepts more than Java: "nan",
 * "inf", hexadecimal digits without an exponent and numbers cut short. */
static const char *find_number(const EerString *s, const char **end, f64 *special) {
    const char *p = (const char *) s->data;
    *end = p + eer_string_size(s);
    while (p < *end && (u8) *p <= ' ') p++;
    while (*end > p && (u8) (*end)[-1] <= ' ') --*end;
    const char *q = p;
    if (q < *end && (*q == '+' || *q == '-')) q++;
    f64 sign = q > p && *p == '-' ? -1 : 1;
    size_t size = (size_t) (*end - q);
    *special = 0;
    if (size == 3 && memcmp(q, "NaN", 3) == 0) *special = __builtin_nan("");
    if (size == 8 && memcmp(q, "Infinity", 8) == 0) *special = sign * __builtin_inf();
    if (*special != 0) return p;
    if (size == 0 || !(is_digit((u8) *q) || *q == '.')) return NULL;
    if (size > 1 && (q[1] | 32) == 'x' && !memchr(q, 'p', size) && !memchr(q, 'P', size)) return NULL;
    if (size > 1 && strchr("fFdD", (*end)[-1]) && (is_digit((u8) (*end)[-2]) || (*end)[-2] == '.')) --*end;
    return p;
}

/* Reads numbers such as -12.5 or 1.5e-7. Leaves everything else to the functions of C. */
static bool read_plain(const EerString *s, f64 *out) {
    const char *p = (const char *) s->data, *end = p + eer_string_size(s);
    bool is_negative = p < end && *p == '-';
    p += is_negative;
    const char *start = p, *point = NULL;
    u64 digits = 0;
    for (; p < end; p++) {
        if (is_digit((u8) *p)) digits = digits * 10 + (u64) (*p - '0');
        else if (*p == '.' && !point) point = p;
        else break;
    }
    i64 count = p - start - (point != NULL);
    if (count == 0 || count > 19) return false; /* more would not fit into `digits` */
    i32 exponent = point ? (i32) (point + 1 - p) : 0;
    if (p < end && (*p | 32) == 'e') {
        p++;
        bool is_small = p < end && *p == '-';
        if (p < end && (*p == '-' || *p == '+')) p++;
        if (p == end || end - p > 4) return false;
        i32 e = 0;
        for (; p < end && is_digit((u8) *p); p++) e = e * 10 + (*p - '0');
        exponent += is_small ? -e : e;
    }
    if (p != end || !eer_decimal_to_f64(digits, exponent, out)) return false;
    if (is_negative) *out = -*out;
    return true;
}

/* Not present if there is no number, or anything else around it. */
f64n eer_Text_parseDouble(const EerString *s) {
    f64 plain;
    if (read_plain(s, &plain)) return (f64n) {plain, true};
    const char *end;
    f64 special;
    const char *p = find_number(s, &end, &special);
    if (!p) return (f64n) {0};
    if (special != 0) return (f64n) {special, true};
    char *stop;
    f64 v = strtod(p, &stop);
    return stop == end ? (f64n) {v, true} : (f64n) {0};
}

f32n eer_Text_parseFloat(const EerString *s) {
    const char *end;
    f64 special;
    const char *p = find_number(s, &end, &special);
    if (!p) return (f32n) {0};
    if (special != 0) return (f32n) {(f32) special, true};
    char *stop;
    f32 v = strtof(p, &stop);
    return stop == end ? (f32n) {v, true} : (f32n) {0};
}
