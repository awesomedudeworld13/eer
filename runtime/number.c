/* Numbers as text. Floating point output matches Java's Double.toString exactly: the shortest
 * decimal that reads back as the same number, or the closest one if there are several.
 * The algorithm is Schubfach, by Raffaello Giulietti: https://drive.google.com/file/d/
 * 1gp5xv4CAa78SVgCeWfGqqI4FfYYYuNFb ("The Schubfach way to render doubles"). */

#include "internal.h"
#include "pow10.h"

i32 eer_format_u64(char *out, u64 v) {
    char tmp[20];
    i32 n = 0;
    do {
        tmp[n++] = (char) ('0' + v % 10);
        v /= 10;
    } while (v);
    for (i32 i = 0; i < n; i++) out[i] = tmp[n - 1 - i];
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

/* Writes digits * 10^e the way Java does. */
static i32 write_decimal(char *out, u64 digits, i32 e) {
    char d[20];
    i32 n = eer_format_u64(d, digits);
    /* The value is 0.d1d2d3... * 10^point */
    i32 point = n + e;
    while (n > 1 && d[n - 1] == '0') n--;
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
static i32 shortest_f64(char *out, i32 q, u64 c, i32 dk) {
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
        if (s_in != t_in) return write_decimal(out, (u64) (s_in ? s10 : t10), k);
    }
    i64 t = s + 1;
    bool s_in = vbl + odd <= s << 2;
    bool t_in = (t << 2) + odd <= vbr;
    if (s_in != t_in) return write_decimal(out, (u64) (s_in ? s : t), k + dk);
    i64 cmp = vb - ((s + t) << 1);
    return write_decimal(out, (u64) (cmp < 0 || (cmp == 0 && !(s & 1)) ? s : t), k + dk);
}

static i32 write_text(char *out, const char *text) {
    size_t n = strlen(text);
    memcpy(out, text, n);
    return (i32) n;
}

i32 eer_format_f64(char *out, f64 v) {
    u64 bits;
    memcpy(&bits, &v, 8);
    u64 t = bits & ((1ull << 52) - 1);
    i32 e = (i32) (bits >> 52) & 0x7FF;
    if (e == 0x7FF && t) return write_text(out, "NaN");
    i32 sign = 0;
    if (bits >> 63) out[sign++] = '-';
    out += sign;
    if (e == 0x7FF) return sign + write_text(out, "Infinity");
    if (e) {
        i32 mq = 1075 - e;
        u64 c = 1ull << 52 | t;
        /* A whole number below 2^53 needs no search. */
        if (mq > 0 && mq < 53 && (c >> mq) << mq == c) return sign + write_decimal(out, c >> mq, 0);
        return sign + shortest_f64(out, -mq, c, 0);
    }
    if (!t) return sign + write_text(out, "0.0");
    if (t < 3) return sign + shortest_f64(out, -1074, 10 * t, -1);
    return sign + shortest_f64(out, -1074, t, 0);
}

static i32 round_to_odd_f32(u64 g, u64 cp) {
    u64 x1 = mul_high(g, cp);
    u64 vb = x1 >> 31;
    return (i32) (vb | (((x1 & 0xFFFFFFFFull) + 0xFFFFFFFFull) >> 32));
}

static i32 shortest_f32(char *out, i32 q, u32 c, i32 dk) {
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
        if (s_in != t_in) return write_decimal(out, (u64) (s_in ? s10 : t10), k);
    }
    i32 t = s + 1;
    bool s_in = vbl + odd <= s << 2;
    bool t_in = (t << 2) + odd <= vbr;
    if (s_in != t_in) return write_decimal(out, (u64) (s_in ? s : t), k + dk);
    i32 cmp = vb - ((s + t) << 1);
    return write_decimal(out, (u64) (cmp < 0 || (cmp == 0 && !(s & 1)) ? s : t), k + dk);
}

i32 eer_format_f32(char *out, f32 v) {
    u32 bits;
    memcpy(&bits, &v, 4);
    u32 t = bits & ((1u << 23) - 1);
    i32 e = (i32) (bits >> 23) & 0xFF;
    if (e == 0xFF && t) return write_text(out, "NaN");
    i32 sign = 0;
    if (bits >> 31) out[sign++] = '-';
    out += sign;
    if (e == 0xFF) return sign + write_text(out, "Infinity");
    if (e) {
        i32 mq = 150 - e;
        u32 c = 1u << 23 | t;
        if (mq > 0 && mq < 24 && (c >> mq) << mq == c) return sign + write_decimal(out, c >> mq, 0);
        return sign + shortest_f32(out, -mq, c, 0);
    }
    if (!t) return sign + write_text(out, "0.0");
    if (t < 8) return sign + shortest_f32(out, -149, 10 * t, -1);
    return sign + shortest_f32(out, -149, t, 0);
}
