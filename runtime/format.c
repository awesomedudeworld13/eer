/* Java's `printf`: reading what a format such as `%-8.2f` asks for, and writing numbers that way.
 * The class Formatter does the rest. */

#include "internal.h"

/* The characters between `%` and the width, in the order in which Java lists them in messages.
 * There `^` stands for an upper case conversion. Formatter uses the same bits. */
static const char FLAGS[] = "-^#+ 0,(<";
enum {
    LEFT = 1,
    UPPER = 2,
    ALTERNATE = 4,
    PLUS = 8,
    SPACE = 16,
    ZERO = 32,
    GROUP = 64,
    PARENTHESES = 128,
    PREVIOUS = 256,
};

/* What a `%` asks for. This is an `int[]` in Formatter. */
typedef struct Spec {
    i32 index; /* of the argument, from 1. 0 means the next one, -1 the last one again, -2 none */
    i32 flags;
    i32 width;      /* -1 if there is none */
    i32 precision;  /* the same */
    i32 conversion; /* the letter, in lower case */
    i32 wrong;      /* what a message has to name */
    i32 point, comma; /* Formatter sets these */
} Spec;

/* The mistakes. Formatter knows them by these numbers. */
enum { UNKNOWN = 1, INDEX, TWICE, WIDTH, PRECISION, NO_WIDTH, MISMATCH, COMBINATION };

static bool is_letter(u8 c) { return (c | 32) >= 'a' && (c | 32) <= 'z'; }

/* A number, or the smallest one if it does not fit. */
static i32 read_number(const u8 **p) {
    i64 n = 0;
    for (; is_digit(**p); ++*p) n = n > INT32_MAX ? n : n * 10 + (**p - '0');
    return n > INT32_MAX ? INT32_MIN : (i32) n;
}

static i32 mistake(Spec *spec, i32 kind, i32 wrong) {
    spec->wrong = wrong;
    return kind;
}

/* These flags do not go with the conversion. */
static i32 without(Spec *spec, i32 flags) {
    flags &= spec->flags;
    return flags ? mistake(spec, MISMATCH, flags) : 0;
}

/* Checks what Java checks, in the same order. */
static i32 check(Spec *spec) {
    i32 flags = spec->flags & ~UPPER;
    bool no_width = spec->width < 0, no_precision = spec->precision < 0;
    switch (spec->conversion) {
        case 'b':
        case 'h':
            if (flags & ALTERNATE) return mistake(spec, MISMATCH, ALTERNATE);
            /* falls through */
        case 's':
            if (flags & LEFT && no_width) return NO_WIDTH;
            return without(spec, PLUS | SPACE | ZERO | GROUP | PARENTHESES);
        case 'c': {
            if (!no_precision) return mistake(spec, PRECISION, spec->precision);
            i32 found = without(spec, ALTERNATE | PLUS | SPACE | ZERO | GROUP | PARENTHESES);
            return found ? found : flags & LEFT && no_width ? NO_WIDTH : 0;
        }
        case '%':
            if (!no_precision) return mistake(spec, PRECISION, spec->precision);
            if (flags & ~LEFT) return mistake(spec, COMBINATION, flags);
            return flags && no_width ? NO_WIDTH : 0;
        case 'n':
            if (!no_precision) return mistake(spec, PRECISION, spec->precision);
            if (!no_width) return mistake(spec, WIDTH, spec->width);
            return flags ? mistake(spec, COMBINATION, flags) : 0;
    }
    if (flags & (LEFT | ZERO) && no_width) return NO_WIDTH;
    if ((flags & (PLUS | SPACE)) == (PLUS | SPACE) || (flags & (LEFT | ZERO)) == (LEFT | ZERO)) {
        return mistake(spec, COMBINATION, spec->flags);
    }
    switch (spec->conversion) {
        case 'd':
        case 'o':
        case 'x':
            if (!no_precision) return mistake(spec, PRECISION, spec->precision);
            return without(spec, spec->conversion == 'd' ? ALTERNATE : GROUP);
        case 'a': return without(spec, PARENTHESES | GROUP);
        case 'e': return without(spec, GROUP);
        case 'g': return without(spec, ALTERNATE);
    }
    return 0;
}

/* Reads what follows a `%` and moves `at` behind it. Returns the mistake that it finds, or 0. */
static i32 parse(const EerString *format, i32 *at, Spec *spec) {
    /* Nothing here has to look for the end: there is a zero byte behind the text. */
    const u8 *start = format->data + *at, *p = start;
    *spec = (Spec) {.width = -1, .precision = -1, .point = spec->point, .comma = spec->comma};
    i32 twice = 0;
    bool has_index = false;
    if (is_digit(*p)) {
        i32 index = read_number(&p);
        has_index = *p == '$';
        if (has_index) p++;
        else p = start;
        if (has_index) spec->index = index;
    }
    for (const char *flag; *p && *p != '^' && (flag = strchr(FLAGS, *p)); p++) {
        i32 bit = 1 << (flag - FLAGS);
        if (spec->flags & bit && !twice) twice = bit;
        spec->flags |= bit;
    }
    if (is_digit(*p)) spec->width = read_number(&p);
    if (*p == '.' && is_digit(p[1])) {
        p++;
        spec->precision = read_number(&p);
    }
    u8 c = *p;
    if (!is_letter(c) && c != '%') {
        /* This is no conversion at all. Java shows the character after the `%`. */
        return mistake(spec, UNKNOWN, *start ? (i32) decode(start) : '%');
    }
    if (has_index && spec->index <= 0) return mistake(spec, INDEX, spec->index);
    if (twice) return mistake(spec, TWICE, twice);
    if (spec->width == INT32_MIN) return mistake(spec, WIDTH, INT32_MIN);
    if (spec->precision == INT32_MIN) return mistake(spec, PRECISION, INT32_MIN);
    if ((c | 32) == 't' && (is_letter(p[1]) || p[1] == '%')) {
        spec->conversion = 't'; /* a date */
        return mistake(spec, UNKNOWN, p[1]);
    }
    if (!strchr("bBhHsScCdoxXeEfgGaA%n", c)) return mistake(spec, UNKNOWN, c);
    if (c >= 'A' && c <= 'Z') {
        spec->flags |= UPPER;
        c |= 32;
    }
    spec->conversion = c;
    if (spec->flags & PREVIOUS) spec->index = -1;
    if (c == '%' || c == 'n') spec->index = -2;
    *at = (i32) (p + 1 - format->data);
    return check(spec);
}

i32 eer_Formatter_find(const EerString *format, i32 at) {
    i32 size = eer_string_size(format);
    const u8 *found = memchr(format->data + at, '%', (size_t) (size - at));
    return found ? (i32) (found - format->data) : size;
}

i32 eer_Formatter_parse(const EerString *format, i32 at, void *spec) {
    parse(format, &at, EER_DATA(spec));
    return at;
}

/* Reads the whole format. Returns the first mistake and describes it in `spec`. */
i32 eer_Formatter_check(const EerString *format, void *spec) {
    i32 at = 0, found = 0;
    while (!found && (at = eer_Formatter_find(format, at)) < eer_string_size(format)) {
        at++;
        found = parse(format, &at, EER_DATA(spec));
    }
    return found;
}

/* ----- numbers ----- */

typedef struct Writer {
    const Spec *spec;
    bool negative;
    u8 *start;
    u8 *digits; /* zeros that fill up the width go here */
    u8 *p;
    i32 hidden; /* bytes that are not the first of a character */
} Writer;

static Writer begin(void *to, i32 at, const void *spec, bool negative) {
    Writer w = {.spec = EER_DATA(spec), .negative = negative, .start = (u8 *) EER_DATA(to) + at};
    w.p = w.start;
    i32 flags = w.spec->flags;
    if (negative) *w.p++ = flags & PARENTHESES ? '(' : '-';
    else if (flags & (PLUS | SPACE)) *w.p++ = flags & PLUS ? '+' : ' ';
    w.digits = w.p;
    return w;
}

static void put(Writer *w, i32 c) {
    i32 size = eer_utf8_encode((char *) w->p, (u32) c);
    w->p += size;
    w->hidden += size - 1;
}

static void put_text(Writer *w, const char *text, i32 size) {
    memcpy(w->p, text, (size_t) size);
    w->p += size;
}

static void put_zeros(Writer *w, i32 count) {
    if (count <= 0) return;
    memset(w->p, '0', (size_t) count);
    w->p += count;
}

/* The digits before the point. */
static void put_whole(Writer *w, const char *digits, i32 count) {
    if (!(w->spec->flags & GROUP)) {
        put_text(w, digits, count);
        return;
    }
    for (i32 i = 0; i < count; i++) {
        if (i > 0 && (count - i) % 3 == 0) put(w, w->spec->comma);
        *w->p++ = (u8) digits[i];
    }
}

/* Fills up the width and returns the size of everything. */
static i32 finish(Writer *w) {
    i32 flags = w->spec->flags;
    bool closes = w->negative && flags & PARENTHESES;
    i32 missing = w->spec->width - (i32) (w->p - w->start) + w->hidden - closes;
    if (missing > 0 && flags & ZERO) {
        memmove(w->digits + missing, w->digits, (size_t) (w->p - w->digits));
        memset(w->digits, '0', (size_t) missing);
        w->p += missing;
        missing = 0;
    }
    if (closes) *w->p++ = ')';
    if (missing > 0) {
        u8 *spaces = w->p;
        if (!(flags & LEFT)) {
            memmove(w->start + missing, w->start, (size_t) (w->p - w->start));
            spaces = w->start;
        }
        memset(spaces, ' ', (size_t) missing);
        w->p += missing;
    }
    return (i32) (w->p - w->start);
}

/* The digits of a whole number in base 8, 10 or 16. Needs the width and three bytes per digit. */
static i32 write_whole(void *to, i32 at, const void *spec, bool negative, const char *digits, i32 count) {
    Writer w = begin(to, at, spec, negative);
    bool upper = w.spec->flags & UPPER;
    if (w.spec->flags & ALTERNATE) put_text(&w, upper ? "0X" : "0x", w.spec->conversion == 'x' ? 2 : 1);
    w.digits = w.p;
    put_whole(&w, digits, count);
    if (upper) {
        for (u8 *p = w.digits; p < w.p; p++) *p = *p >= 'a' ? *p - 32 : *p;
    }
    return finish(&w);
}

/* `bits` is the size of the type, which `%x` needs for negative numbers, or 0 for `ulong`. */
i32 eer_Formatter_writeLong(void *to, i32 at, const void *spec, i64 v, i32 bits) {
    i32 conversion = ((const Spec *) EER_DATA(spec))->conversion;
    char digits[EER_NUMBER_MAX];
    if (conversion == 'd') {
        bool negative = v < 0 && bits;
        i32 count = eer_format_u64(digits, negative ? -(u64) v : (u64) v);
        return write_whole(to, at, spec, negative, digits, count);
    }
    u64 rest = (u64) v;
    if (bits && bits < 64) rest &= (1ull << bits) - 1;
    i32 shift = conversion == 'x' ? 4 : 3, start = EER_NUMBER_MAX;
    do {
        digits[--start] = "0123456789abcdef"[rest & ((1u << shift) - 1)];
        rest >>= shift;
    } while (rest);
    return write_whole(to, at, spec, false, digits + start, EER_NUMBER_MAX - start);
}

i32 eer_Formatter_writeDigits(void *to, i32 at, const void *spec, bool negative, const EerString *digits) {
    return write_whole(to, at, spec, negative, (const char *) digits->data, eer_string_size(digits));
}

/* Keeps some of the digits and rounds half up. Returns how many there are now: none for zero. */
static i32 round_digits(char *digits, i32 count, i64 keep, i32 *point) {
    if (keep >= count) return count;
    if (keep < 0) return 0;
    bool up = digits[keep] >= '5';
    i32 n = (i32) keep;
    if (up) {
        while (n > 0 && digits[n - 1] == '9') n--;
        if (n > 0) {
            digits[n - 1]++;
        } else {
            digits[0] = '1';
            n = 1;
            ++*point;
        }
    }
    return n;
}

/* 0.d1d2d3... * 10^point without an exponent. There is room for zeros behind the digits. */
static void put_plain(Writer *w, char *digits, i32 count, i32 point, i32 places) {
    if (count == 0) point = 0;
    if (point > 0) {
        if (count < point) memset(digits + count, '0', (size_t) (point - count));
        put_whole(w, digits, point);
    } else {
        *w->p++ = '0';
    }
    if (places > 0 || w->spec->flags & ALTERNATE) put(w, w->spec->point);
    if (places <= 0) return;
    i32 zeros = point < 0 ? -point : 0, from = point > 0 ? point : 0;
    if (zeros > places) zeros = places;
    i32 more = count > from ? count - from : 0;
    if (more > places - zeros) more = places - zeros;
    put_zeros(w, zeros);
    put_text(w, digits + from, more);
    put_zeros(w, places - zeros - more);
}

/* d1.d2d3... with an exponent. */
static void put_scientific(Writer *w, const char *digits, i32 count, i32 point, i32 places) {
    *w->p++ = count ? (u8) digits[0] : '0';
    if (places > 0 || w->spec->flags & ALTERNATE) put(w, w->spec->point);
    i32 more = count > 1 ? count - 1 : 0;
    put_text(w, digits + 1, more);
    put_zeros(w, places - more);
    i32 exponent = count ? point - 1 : 0;
    *w->p++ = w->spec->flags & UPPER ? 'E' : 'e';
    *w->p++ = exponent < 0 ? '-' : '+';
    if (exponent < 0) exponent = -exponent;
    if (exponent < 10) *w->p++ = '0';
    w->p += eer_format_u64((char *) w->p, (u64) exponent);
}

i32 eer_format_hex(char *out, f64 v) {
    if (v - v != 0) return eer_format_f64(out, v);
    u64 bits = (u64) eer_f64_bits(v), digits = bits & ((1ull << 52) - 1);
    i32 exponent = (i32) (bits >> 52) & 0x7FF;
    char *p = out;
    if (bits >> 63) *p++ = '-';
    memcpy(p, exponent ? "0x1." : "0x0.", 4);
    p += 4;
    do {
        *p++ = "0123456789abcdef"[digits >> 48];
        digits = digits << 4 & ((1ull << 52) - 1);
    } while (digits);
    *p++ = 'p';
    if (exponent == 0) exponent = v == 0 ? 1023 : 1;
    return (i32) (p - out) + eer_format_i64(p, exponent - 1023);
}

/* `%a` cuts the number to some hexadecimal digits, and rounds to an even one if in doubt. */
static void put_hex(Writer *w, f64 v) {
    i32 places = w->spec->precision == 0 ? 1 : w->spec->precision, less = 0;
    bool upper = w->spec->flags & UPPER;
    if (v != 0 && places >= 1 && places <= 12) {
        if (v < 0x1p-1022) {
            v *= 0x1p54;
            less = 54;
        }
        i32 shift = 52 - 4 * places;
        u64 bits = (u64) eer_f64_bits(v), cut = bits & ((1ull << shift) - 1), half = 1ull << (shift - 1);
        bits >>= shift;
        if (cut > half || (cut == half && bits & 1)) bits++;
        v = eer_f64_of_bits((i64) (bits << shift));
    }
    char text[EER_NUMBER_MAX + 1], *exponent;
    if (v - v != 0) strcpy(text, "0x1.0p1024"); /* because of rounding */
    else text[eer_format_hex(text, v)] = 0;
    exponent = strchr(text, 'p');
    if (less) exponent[1 + eer_format_i64(exponent + 1, atoi(exponent + 1) - less)] = 0;
    i32 digits = (i32) (exponent - text) - 4;
    if (upper) {
        for (char *p = text; *p; p++) *p = *p >= 'a' ? (char) (*p - 32) : *p;
    }
    put_text(w, text, 2);
    /* Java forgets the zeros behind the digits here, so the result can be too long. */
    if (w->spec->flags & ZERO) {
        put_zeros(w, w->spec->width - (i32) (w->digits - w->start) - (i32) strlen(text));
    }
    put_text(w, text + 2, 2 + digits);
    put_zeros(w, places - digits);
    put_text(w, exponent, (i32) strlen(exponent));
}

static void put_number(Writer *w, char *digits, i32 count, i32 point, i32 places) {
    switch (w->spec->conversion) {
        case 'f':
            count = round_digits(digits, count, (i64) point + places, &point);
            put_plain(w, digits, count, point, places);
            break;
        case 'e':
            count = round_digits(digits, count, (i64) places + 1, &point);
            put_scientific(w, digits, count, point, places);
            break;
        default:
            if (places == 0) places = 1;
            count = round_digits(digits, count, places, &point);
            if (count == 0) point = 1;
            if (point >= -3 && point <= places) put_plain(w, digits, count, point, places - point);
            else put_scientific(w, digits, count, point, places - 1);
    }
}

/* A `decimal`, which is 0.d1d2d3... * 10^point. There has to be room for its digits before the
 * point, those after it, the width, and 48 more bytes. */
i32 eer_Formatter_writeDecimal(void *to, i32 at, const void *how, bool negative, const EerString *text, i32 point) {
    const Spec *spec = EER_DATA(how);
    i32 count = eer_string_size(text);
    char *digits = malloc((size_t) count + (size_t) (point > 0 ? point : 0) + 1);
    if (!digits) abort();
    memcpy(digits, text->data, (size_t) count);
    if (count == 1 && digits[0] == '0') count = 0;
    Writer w = begin(to, at, how, negative);
    put_number(&w, digits, count, point, spec->precision < 0 ? 6 : spec->precision);
    free(digits);
    return finish(&w);
}

/* Returns how many bytes it wrote. If there is too little room it writes nothing, and returns how
 * many it needs as a negative number. */
i32 eer_Formatter_writeDouble(void *to, i32 at, const void *how, f64 v) {
    const Spec *spec = EER_DATA(how);
    char digits[360]; /* the largest number has 309 digits before the point */
    i32 count = 0, point = 0, places = spec->precision < 0 ? 6 : spec->precision;
    bool is_finite = v - v == 0;
    if (is_finite && v != 0 && spec->conversion != 'a') count = eer_digits_f64(digits, __builtin_fabs(v), &point);
    i64 needed = (i64) places + (spec->width > 0 ? spec->width : 0) + (point > 0 ? 2 * point : 0) + 48;
    if (needed > INT32_MAX) needed = INT32_MAX;
    if (EER_LENGTH(to) - at < needed) return -(i32) needed;

    Writer w = begin(to, at, how, eer_f64_bits(v) < 0 && v == v);
    if (!is_finite) {
        Spec plain = *spec;
        plain.flags &= ~ZERO;
        w.spec = &plain;
        if (v != v) {
            w.p = w.start; /* no sign */
            put_text(&w, spec->flags & UPPER ? "NAN" : "NaN", 3);
        } else {
            put_text(&w, spec->flags & UPPER ? "INFINITY" : "Infinity", 8);
        }
        return finish(&w);
    }
    if (spec->conversion == 'a') put_hex(&w, __builtin_fabs(v));
    else put_number(&w, digits, count, point, places);
    return finish(&w);
}
