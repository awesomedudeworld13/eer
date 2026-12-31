/* Numbers as text. Floating point output matches Java's Double.toString exactly: the shortest
 * decimal that reads back as the same number, or the closest one if there are several.
 * The algorithm is Schubfach, by Raffaello Giulietti: https://drive.google.com/file/d/
 * 1gp5xv4CAa78SVgCeWfGqqI4FfYYYuNFb ("The Schubfach way to render doubles"). */

#include "internal.h"
#include "pow10.h"

/* The numbers from 00 to 99. Two digits at a time are faster than one. */
static const char PAIRS[] =
    "0001020304050607080910111213141516171819202122232425262728293031323334353637383940414243444546474849"
    "5051525354555657585960616263646566676869707172737475767778798081828384858687888990919293949596979899";

static i32 count_digits(u64 v) {
    static const u64 TENS[] = {
        1ull, 10ull, 100ull, 1000ull, 10000ull, 100000ull, 1000000ull, 10000000ull, 100000000ull,
        1000000000ull, 10000000000ull, 100000000000ull, 1000000000000ull, 10000000000000ull,
        100000000000000ull, 1000000000000000ull, 10000000000000000ull, 100000000000000000ull,
        1000000000000000000ull, 10000000000000000000ull,
    };
    v |= 1;
    i32 n = (64 - __builtin_clzll(v)) * 1233 >> 12; /* 1233 / 4096 is a little more than log10(2) */
    return n + (v >= TENS[n]);
}

i32 eer_format_u64(char *out, u64 v) {
    i32 n = count_digits(v);
    char *p = out + n;
    while (v >= 100) {
        u64 rest = v / 100;
        p -= 2;
        memcpy(p, PAIRS + 2 * (v - rest * 100), 2);
        v = rest;
    }
    if (v < 10) *out = (char) ('0' + v);
    else memcpy(out, PAIRS + 2 * v, 2);
    return n;
}

i32 eer_format_i64(char *out, i64 v) {
    if (v >= 0) return eer_format_u64(out, (u64) v);
    *out = '-';
    return 1 + eer_format_u64(out + 1, -(u64) v);
}

/* floor(log10(2^e)), floor(log10(3/4 * 2^e)) and floor(log2(10^e)) */
static i32 floor_log10_pow2(i32 e) { return (i32) ((e * 661971961083LL) >> 41); }
static i32 floor_log10_three_quarters_pow2(i32 e) {
    return (i32) ((e * 661971961083LL - 274743187321LL) >> 41);
}
static i32 floor_log2_pow10(i32 e) { return (i32) ((e * 913124641741LL) >> 38); }

static u64 mul_high(u64 a, u64 b) { return (u64) (((unsigned __int128) a * b) >> 64); }

#define MASK63 0x7FFFFFFFFFFFFFFFull

/* Multiplies by a power of ten and rounds to odd, which keeps later comparisons exact. */
static i64 round_to_odd(u64 g1, u64 g0, u64 cp) {
    u64 x1 = mul_high(g0, cp);
    u64 y0 = g1 * cp;
    u64 y1 = mul_high(g1, cp);
    u64 z = (y0 >> 1) + x1;
    u64 w = y1 + (z >> 63);
    return (i64) (w | (((z & MASK63) + MASK63) >> 63));
}

/* A number in decimal: digits * 10^exponent. */
typedef struct Decimal {
    u64 digits;
    i32 exponent;
} Decimal;

/* The digits without zeros at the end. The value is 0.d1d2d3... * 10^point. */
static i32 split_decimal(char *digits, Decimal v, i32 *point) {
    i32 n = eer_format_u64(digits, v.digits);
    *point = n + v.exponent;
    while (n > 1 && digits[n - 1] == '0') n--;
    return n;
}

/* Writes a number the way Java does. */
static i32 write_decimal(char *out, Decimal v) {
    char d[20];
    i32 point, n = split_decimal(d, v, &point);
    char *p = out;
    if (point > 0 && point <= 7) {
        for (i32 i = 0; i < point; i++) *p++ = i < n ? d[i] : '0';
        *p++ = '.';
        if (n <= point) *p++ = '0';
        for (i32 i = point; i < n; i++) *p++ = d[i];
    } else if (point > -3 && point <= 0) {
        *p++ = '0';
        *p++ = '.';
        for (i32 i = point; i < 0; i++) *p++ = '0';
        for (i32 i = 0; i < n; i++) *p++ = d[i];
    } else {
        *p++ = d[0];
        *p++ = '.';
        if (n == 1) *p++ = '0';
        for (i32 i = 1; i < n; i++) *p++ = d[i];
        *p++ = 'E';
        p += eer_format_i64(p, point - 1);
    }
    return (i32) (p - out);
}

/* The number is c * 2^q. `dk` corrects the exponent after scaling a very small number. */
static Decimal shortest_f64(i32 q, u64 c, i32 dk) {
    i64 odd = c & 1;
    u64 cb = c << 2;
    u64 cbr = cb + 2, cbl;
    i32 k;
    if (c != 1ull << 52 || q == -1074) {
        cbl = cb - 2;
        k = floor_log10_pow2(q);
    } else {
        /* The next smaller number is only half as far away. */
        cbl = cb - 1;
        k = floor_log10_three_quarters_pow2(q);
    }
    i32 h = q + floor_log2_pow10(-k) + 2;
    u64 g1 = POW10[k + 324][0], g0 = POW10[k + 324][1];
    i64 vb = round_to_odd(g1, g0, cb << h);
    i64 vbl = round_to_odd(g1, g0, cbl << h);
    i64 vbr = round_to_odd(g1, g0, cbr << h);
    i64 s = vb >> 2;
    if (s >= 100) {
        /* Try one digit less. */
        i64 s10 = s / 10 * 10;
        i64 t10 = s10 + 10;
        bool s_in = vbl + odd <= s10 << 2;
        bool t_in = (t10 << 2) + odd <= vbr;
        if (s_in != t_in) return (Decimal) {(u64) (s_in ? s10 : t10), k};
    }
    i64 t = s + 1;
    bool s_in = vbl + odd <= s << 2;
    bool t_in = (t << 2) + odd <= vbr;
    if (s_in != t_in) return (Decimal) {(u64) (s_in ? s : t), k + dk};
    i64 cmp = vb - ((s + t) << 1);
    return (Decimal) {(u64) (cmp < 0 || (cmp == 0 && !(s & 1)) ? s : t), k + dk};
}

/* ----- text as numbers ----- */

/* high * 2^64 + low, times 2^shift, rounded to the nearest number. `rest` tells that a little is missing.
 * Not for numbers so small that they have fewer digits. `high` is not 0. */
static bool round_f64(u64 high, u64 low, bool rest, i32 shift, u64 *bits) {
    i32 zeros = __builtin_clzll(high);
    if (zeros) high = high << zeros | low >> (64 - zeros);
    low <<= zeros;
    u64 m = high >> 11, half = high & 0x7FF;
    bool more = low != 0 || rest;
    if (half > 0x400 || (half == 0x400 && (more || (m & 1)))) m++;
    i32 e = shift - zeros + 64 + 11 + 52 + 1023; /* of m * 2^(e - 1075) */
    if (e <= 0 || e >= 2046) return false;
    *bits = ((u64) e << 52) + (m - (1ull << 52)); /* if m has become 2^53, this adds one to e */
    return true;
}

bool eer_decimal_to_f64(u64 digits, i32 exponent, f64 *out) {
    static const f64 TENS[] = {
        1e0, 1e1, 1e2, 1e3, 1e4, 1e5, 1e6, 1e7, 1e8, 1e9, 1e10, 1e11,
        1e12, 1e13, 1e14, 1e15, 1e16, 1e17, 1e18, 1e19, 1e20, 1e21, 1e22,
    };
    if (digits == 0) {
        *out = 0;
        return true;
    }
    if (digits <= 1ull << 53 && exponent >= -22 && exponent <= 22) {
        /* Both numbers are exact, so the result is only rounded once. */
        *out = exponent < 0 ? (f64) digits / TENS[-exponent] : (f64) digits * TENS[exponent];
        return true;
    }
    if (exponent < -292 || exponent > 292) return false;
    /* The power of ten is at most g and at least g - 1, so the result is between digits * (g - 1)
     * and digits * g. If both round to the same number, that is the right one. */
    const u64 *row = POW10[324 - exponent];
    unsigned __int128 g = (unsigned __int128) row[0] << 63 | row[1];
    i32 zeros = __builtin_clzll(digits);
    digits <<= zeros;
    unsigned __int128 low = (unsigned __int128) digits * (u64) g;
    unsigned __int128 high = (unsigned __int128) digits * (u64) (g >> 64) + (u64) (low >> 64);
    u64 last = (u64) low;
    unsigned __int128 below = high - (last < digits); /* and the last 64 bits are last - digits */
    i32 shift = floor_log2_pow10(exponent) - 125 - zeros + 64;
    u64 a, b;
    if (!round_f64((u64) (high >> 64), (u64) high, last != 0, shift, &a)) return false;
    if (!round_f64((u64) (below >> 64), (u64) below, last != digits, shift, &b) || a != b) return false;
    memcpy(out, &a, sizeof *out);
    return true;
}

/* ----- numbers as text ----- */

static i32 write_text(char *out, const char *text) {
    size_t n = strlen(text);
    memcpy(out, text, n);
    return (i32) n;
}

/* The shortest decimal for a finite number, without its sign. */
static Decimal decimal_f64(u64 bits) {
    u64 t = bits & ((1ull << 52) - 1);
    i32 e = (i32) (bits >> 52) & 0x7FF;
    if (e) {
        i32 mq = 1075 - e;
        u64 c = 1ull << 52 | t;
        /* A whole number below 2^53 needs no search. */
        if (mq > 0 && mq < 53 && (c >> mq) << mq == c) return (Decimal) {c >> mq, 0};
        return shortest_f64(-mq, c, 0);
    }
    if (!t) return (Decimal) {0, 0};
    return t < 3 ? shortest_f64(-1074, 10 * t, -1) : shortest_f64(-1074, t, 0);
}

i32 eer_digits_f64(char *digits, f64 v, i32 *point) {
    return split_decimal(digits, decimal_f64((u64) eer_f64_bits(v)), point);
}

i32 eer_format_f64(char *out, f64 v) {
    if (v != v) return write_text(out, "NaN");
    u64 bits = (u64) eer_f64_bits(v);
    i32 sign = (i32) (bits >> 63);
    *out = '-';
    out += sign;
    if (v - v != 0) return sign + write_text(out, "Infinity");
    return sign + write_decimal(out, decimal_f64(bits));
}

static i32 round_to_odd_f32(u64 g, u64 cp) {
    u64 x1 = mul_high(g, cp);
    u64 vb = x1 >> 31;
    return (i32) (vb | (((x1 & 0xFFFFFFFFull) + 0xFFFFFFFFull) >> 32));
}

static Decimal shortest_f32(i32 q, u32 c, i32 dk) {
    i32 odd = c & 1;
    u64 cb = (u64) c << 2;
    u64 cbr = cb + 2, cbl;
    i32 k;
    if (c != 1u << 23 || q == -149) {
        cbl = cb - 2;
        k = floor_log10_pow2(q);
    } else {
        cbl = cb - 1;
        k = floor_log10_three_quarters_pow2(q);
    }
    i32 h = q + floor_log2_pow10(-k) + 33;
    u64 g = POW10[k + 324][0] + 1;
    i32 vb = round_to_odd_f32(g, cb << h);
    i32 vbl = round_to_odd_f32(g, cbl << h);
    i32 vbr = round_to_odd_f32(g, cbr << h);
    i32 s = vb >> 2;
    if (s >= 100) {
        i32 s10 = s / 10 * 10;
        i32 t10 = s10 + 10;
        bool s_in = vbl + odd <= s10 << 2;
        bool t_in = (t10 << 2) + odd <= vbr;
        if (s_in != t_in) return (Decimal) {(u64) (s_in ? s10 : t10), k};
    }
    i32 t = s + 1;
    bool s_in = vbl + odd <= s << 2;
    bool t_in = (t << 2) + odd <= vbr;
    if (s_in != t_in) return (Decimal) {(u64) (s_in ? s : t), k + dk};
    i32 cmp = vb - ((s + t) << 1);
    return (Decimal) {(u64) (cmp < 0 || (cmp == 0 && !(s & 1)) ? s : t), k + dk};
}

i32 eer_format_f32(char *out, f32 v) {
    if (v != v) return write_text(out, "NaN");
    u32 bits = (u32) eer_f32_bits(v);
    i32 sign = (i32) (bits >> 31);
    *out = '-';
    out += sign;
    if (v - v != 0) return sign + write_text(out, "Infinity");
    u32 t = bits & ((1u << 23) - 1);
    i32 e = (i32) (bits >> 23) & 0xFF;
    if (e) {
        i32 mq = 150 - e;
        u32 c = 1u << 23 | t;
        if (mq > 0 && mq < 24 && (c >> mq) << mq == c) {
            return sign + write_decimal(out, (Decimal) {c >> mq, 0});
        }
        return sign + write_decimal(out, shortest_f32(-mq, c, 0));
    }
    if (!t) return sign + write_text(out, "0.0");
    return sign + write_decimal(out, t < 8 ? shortest_f32(-149, 10 * t, -1) : shortest_f32(-149, t, 0));
}
