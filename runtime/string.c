/* Strings. */

#include "internal.h"
#include <wctype.h>

EerString *eer_string_alloc(i32 size, i32 length) {
    EerString *s = eer_new(&eer_string_type, sizeof(EerString) + (size_t) size + 1);
    s->lens = EER_LENS(length, size);
    return s;
}

static i32 count_chars(const u8 *s, i32 size) {
    i32 n = 0;
    /* Every byte except the continuation bytes 10xxxxxx starts a character. */
    for (i32 i = 0; i < size; i++) n += (s[i] & 0xC0) != 0x80;
    return n;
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

EerString *eer_concat(const EerPart *parts, i32 n) {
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

/* ----- characters and parts of a string ----- */

static bool is_ascii(const EerString *s) { return eer_string_size(s) == eer_string_length(s); }

/* How many bytes the character that starts with this byte has. */
static i32 char_size(u8 first) { return first < 0x80 ? 1 : first < 0xE0 ? 2 : first < 0xF0 ? 3 : 4; }

/* Where character `i` starts. */
static i32 byte_at(const EerString *s, i32 i) {
    if (is_ascii(s)) return i;
    i32 at = 0;
    while (i-- > 0) at += char_size(s->data[at]);
    return at;
}

/* Which character starts at byte `at`. */
static i32 char_index(const EerString *s, i32 at) {
    return is_ascii(s) ? at : count_chars(s->data, at);
}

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
    i32 start = byte_at(s, from), end = start;
    if (is_ascii(s)) end = to;
    else for (i32 i = from; i < to; i++) end += char_size(s->data[end]);
    EerString *part = eer_string_alloc(end - start, to - from);
    memcpy(part->data, s->data + start, (size_t) (end - start));
    return part;
}

/* ----- comparing and searching ----- */

/* The same as in Java, which counts characters above U+FFFF as two. */
i32 eer_String_hashCode(EerString *s) {
    if (s->hash) return s->hash;
    u32 h = 0;
    i32 size = eer_string_size(s);
    if (is_ascii(s)) {
        for (i32 i = 0; i < size; i++) h = h * 31 + s->data[i];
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

i32 eer_String_find(const EerString *s, const EerString *part, i32 from) {
    i32 length = eer_string_length(s);
    if (from < 0) from = 0;
    if (from > length) return -1;
    i32 start = byte_at(s, from), size = eer_string_size(part);
    if (size == 0) return from;
    const u8 *at = memmem(s->data + start, (size_t) (eer_string_size(s) - start), part->data, (size_t) size);
    return at ? char_index(s, (i32) (at - s->data)) : -1;
}

i32 eer_String_findLast(const EerString *s, const EerString *part, i32 from) {
    i32 size = eer_string_size(part), last = eer_string_length(s) - eer_string_length(part);
    if (from > last) from = last;
    if (from < 0) return -1;
    for (i32 at = byte_at(s, from); at >= 0; at--) {
        if (memcmp(s->data + at, part->data, (size_t) size) == 0) return char_index(s, at);
    }
    return -1;
}

bool eer_String_hasAt(const EerString *s, const EerString *part, i32 at) {
    if (at < 0 || at > eer_string_length(s)) return false;
    i32 start = byte_at(s, at), size = eer_string_size(part);
    return size <= eer_string_size(s) - start && memcmp(s->data + start, part->data, (size_t) size) == 0;
}

bool eer_String_endsWith(const EerString *s, const EerString *end) {
    i32 size = eer_string_size(end), start = eer_string_size(s) - size;
    return start >= 0 && memcmp(s->data + start, end->data, (size_t) size) == 0;
}

/* ----- changing a string ----- */

static EerString *map_chars(const EerString *s, wint_t (*f)(wint_t)) {
    i32 size = eer_string_size(s), length = eer_string_length(s);
    if (is_ascii(s)) {
        EerString *out = eer_string_alloc(size, length);
        for (i32 i = 0; i < size; i++) out->data[i] = (u8) f(s->data[i]);
        return out;
    }
    char *buffer = malloc((size_t) size * 2 + 4);
    i32 n = 0;
    for (i32 i = 0; i < size; i += char_size(s->data[i])) {
        n += eer_utf8_encode(buffer + n, (u32) f((wint_t) decode(s->data + i)));
    }
    EerString *out = eer_string_alloc(n, length);
    memcpy(out->data, buffer, (size_t) n);
    free(buffer);
    return out;
}

EerString *eer_String_upper(const EerString *s) { return map_chars(s, towupper); }
EerString *eer_String_lower(const EerString *s) { return map_chars(s, towlower); }

EerString *eer_String_replaceAllText(const EerString *s, const EerString *from, const EerString *to) {
    i32 size = eer_string_size(s), from_size = eer_string_size(from), to_size = eer_string_size(to);
    if (from_size == 0) return (EerString *) s;
    i32 count = 0;
    const u8 *end = s->data + size, *p = s->data, *at;
    while ((at = memmem(p, (size_t) (end - p), from->data, (size_t) from_size))) {
        count++;
        p = at + from_size;
    }
    if (!count) return (EerString *) s;
    EerString *out = eer_string_alloc(size + count * (to_size - from_size),
        eer_string_length(s) + count * (eer_string_length(to) - eer_string_length(from)));
    u8 *q = out->data;
    p = s->data;
    while ((at = memmem(p, (size_t) (end - p), from->data, (size_t) from_size))) {
        memcpy(q, p, (size_t) (at - p));
        q += at - p;
        memcpy(q, to->data, (size_t) to_size);
        q += to_size;
        p = at + from_size;
    }
    memcpy(q, p, (size_t) (end - p));
    return out;
}

/* ----- text as an array of bytes ----- */

EerString *eer_String_fromBytes(const void *bytes, i32 from, i32 to) {
    return eer_string_of((const char *) EER_DATA(bytes) + from, to - from);
}

void eer_String_copyBytes(const EerString *s, void *to, i32 at) {
    memcpy((char *) EER_DATA(to) + at, s->data, (size_t) eer_string_size(s));
}

i32 eer_char_encode(void *to, i32 at, u32 c) { return eer_utf8_encode((char *) EER_DATA(to) + at, c); }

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
EerString *eer_Text_ofChar(u32 c) {
    char text[4];
    return eer_string_of(text, eer_utf8_encode(text, c));
}
EerString *eer_Text_inBase(u64 v, i32 base) {
    char text[64];
    i32 at = 64;
    do {
        text[--at] = "0123456789abcdefghijklmnopqrstuvwxyz"[v % (u64) base];
        v /= (u64) base;
    } while (v);
    return eer_string_of(text + at, 64 - at);
}

/* The digits of the shortest text for the number, and where its decimal point is: the value is
 * 0.d1d2d3... * 10^point. This is what Java rounds when it formats a number. */
static i32 shortest_digits(f64 v, char *digits, i32 *point) {
    char text[EER_NUMBER_MAX];
    i32 n = eer_format_f64(text, v), count = 0, exponent = 0, before = -1;
    for (i32 i = 0; i < n; i++) {
        if (text[i] == '.') before = count;
        else if (text[i] == 'E') {
            text[n] = 0;
            exponent = atoi(text + i + 1);
            break;
        } else digits[count++] = text[i];
    }
    *point = before + exponent;
    i32 zeros = 0;
    while (zeros < count - 1 && digits[zeros] == '0') zeros++;
    memmove(digits, digits + zeros, (size_t) (count - zeros));
    *point -= zeros;
    return count - zeros;
}

/* Rounds half up to `keep` digits, and may add one in front. */
static i32 round_digits(char *digits, i32 count, i32 keep, i32 *point) {
    if (keep >= count) return count;
    if (keep < 0) return 0;
    bool up = digits[keep] >= '5';
    i32 i = keep - 1;
    for (; up && i >= 0; i--) {
        if (digits[i] == '9') digits[i] = '0';
        else {
            digits[i]++;
            up = false;
        }
    }
    if (up) {
        memmove(digits + 1, digits, (size_t) keep);
        digits[0] = '1';
        ++*point;
        keep++;
    }
    return keep;
}

EerString *eer_Text_fixed(f64 v, i32 places) {
    if (v != v || v == __builtin_inf() || v == -__builtin_inf()) return eer_Text_ofDouble(v);
    char digits[EER_NUMBER_MAX + 1];
    bool negative = __builtin_signbit(v);
    i32 point, count = shortest_digits(negative ? -v : v, digits, &point);
    count = round_digits(digits, count, point + places, &point);
    i32 whole = point > 0 ? point : 1;
    i32 size = negative + whole + (places > 0 ? 1 + places : 0);
    EerString *s = eer_string_alloc(size, size);
    u8 *p = s->data;
    if (negative) *p++ = '-';
    for (i32 i = point - whole; i < point + places; i++) {
        if (i == point) *p++ = '.';
        *p++ = (u8) (i >= 0 && i < count ? digits[i] : '0');
    }
    return s;
}

EerString *eer_Text_scientific(f64 v, i32 places) {
    if (v != v || v == __builtin_inf() || v == -__builtin_inf()) return eer_Text_ofDouble(v);
    char digits[EER_NUMBER_MAX + 1], end[16];
    bool negative = __builtin_signbit(v);
    i32 point, count = shortest_digits(negative ? -v : v, digits, &point);
    count = round_digits(digits, count, places + 1, &point);
    i32 exponent = v == 0 ? 0 : point - 1;
    i32 end_size = snprintf(end, sizeof end, "e%c%02d", exponent < 0 ? '-' : '+', abs(exponent));
    i32 size = negative + 1 + (places > 0 ? 1 + places : 0) + end_size;
    EerString *s = eer_string_alloc(size, size);
    u8 *p = s->data;
    if (negative) *p++ = '-';
    for (i32 i = 0; i <= places; i++) {
        if (i == 1) *p++ = '.';
        *p++ = (u8) (i < count ? digits[i] : '0');
    }
    memcpy(p, end, (size_t) end_size);
    return s;
}

/* The number in a text, with spaces around it allowed. Not present if there is anything else. */
f64n eer_Text_parseDouble(const EerString *s) {
    const char *p = (const char *) s->data, *end = p + eer_string_size(s);
    while (p < end && (u8) *p <= ' ') p++;
    while (end > p && (u8) end[-1] <= ' ') end--;
    const char *q = p;
    if (q < end && (*q == '+' || *q == '-')) q++;
    bool negative = q > p && *p == '-';
    if (end - q == 3 && memcmp(q, "NaN", 3) == 0) return (f64n) {__builtin_nan(""), true};
    if (end - q == 8 && memcmp(q, "Infinity", 8) == 0) {
        return (f64n) {negative ? -__builtin_inf() : __builtin_inf(), true};
    }
    /* C accepts more than Java: "nan", "inf" and numbers cut short. */
    if (q == end || !((*q >= '0' && *q <= '9') || *q == '.')) return (f64n) {0};
    char *stop;
    f64 v = strtod(p, &stop);
    if (stop < end && stop > p && stop + 1 == end && strchr("fFdD", *stop)) stop++;
    if (stop != end) return (f64n) {0};
    return (f64n) {v, true};
}
