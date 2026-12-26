/* Arithmetic on whole numbers of any size, for std/bigint.eer. A number is an array of 64-bit
 * digits, the lowest one first. The sign is kept elsewhere. All results fit in the arrays that the
 * caller made for them. */

#include "internal.h"

typedef unsigned __int128 u128;

/* r = a + b, where a is at least as long as b. Returns what is carried over. */
static u64 big_add(u64 *r, const u64 *a, i32 an, const u64 *b, i32 bn) {
    u64 carry = 0;
    i32 i = 0;
    for (; i < bn; i++) {
        u128 sum = (u128) a[i] + b[i] + carry;
        r[i] = (u64) sum;
        carry = (u64) (sum >> 64);
    }
    for (; i < an; i++) {
        r[i] = a[i] + carry;
        carry = r[i] < carry;
    }
    return carry;
}

/* r = a - b, where a is at least as large as b. */
static void big_subtract(u64 *r, const u64 *a, i32 an, const u64 *b, i32 bn) {
    u64 borrow = 0;
    i32 i = 0;
    for (; i < bn; i++) {
        u128 rest = (u128) a[i] - b[i] - borrow;
        r[i] = (u64) rest;
        borrow = (u64) (rest >> 64) & 1;
    }
    for (; i < an; i++) {
        u64 digit = a[i];
        r[i] = digit - borrow;
        borrow = digit < borrow;
    }
}

/* r = r + a * m, and returns the next digit. */
static u64 big_add_product(u64 *r, const u64 *a, i32 an, u64 m) {
    u64 carry = 0;
    for (i32 i = 0; i < an; i++) {
        u128 sum = (u128) a[i] * m + r[i] + carry;
        r[i] = (u64) sum;
        carry = (u64) (sum >> 64);
    }
    return carry;
}

static void big_multiply_plain(u64 *r, const u64 *a, i32 an, const u64 *b, i32 bn) {
    memset(r, 0, (size_t) (an + bn) * 8);
    for (i32 i = 0; i < bn; i++) r[an + i] = big_add_product(r + i, a, an, b[i]);
}

/* From this many digits on, Karatsuba's method is faster. std/bigint.eer knows this, too. */
#define KARATSUBA 40

/* Two numbers of the same length. `t` needs room for 4n + 400 digits. */
static void big_multiply_same(u64 *r, const u64 *a, const u64 *b, i32 n, u64 *t) {
    if (n < KARATSUBA) {
        big_multiply_plain(r, a, n, b, n);
        return;
    }
    i32 low = n / 2, high = n - low, wide = high + 1;
    big_multiply_same(r, a, b, low, t);
    big_multiply_same(r + 2 * low, a + low, b + low, high, t);
    u64 *a_sum = t, *b_sum = t + wide, *middle = t + 2 * wide;
    a_sum[high] = big_add(a_sum, a + low, high, a, low);
    b_sum[high] = big_add(b_sum, b + low, high, b, low);
    big_multiply_same(middle, a_sum, b_sum, wide, t + 4 * wide);
    big_subtract(middle, middle, 2 * wide, r, 2 * low);
    big_subtract(middle, middle, 2 * wide, r + 2 * low, 2 * high);
    /* Its highest digits are zero, so that it fits. */
    i32 size = 2 * wide, room = 2 * n - low;
    big_add(r + low, r + low, room, middle, size < room ? size : room);
}

i32 eer_big_compare(const void *a, const void *b) {
    /* Another thread may be replacing one of the numbers with a small one. */
    if (EER_UNLIKELY(!a || !b)) return (a != NULL) - (b != NULL);
    i32 an = EER_LENGTH(a), bn = EER_LENGTH(b);
    if (an != bn) return an < bn ? -1 : 1;
    const u64 *x = EER_DATA(a), *y = EER_DATA(b);
    for (i32 i = an - 1; i >= 0; i--) {
        if (x[i] != y[i]) return x[i] < y[i] ? -1 : 1;
    }
    return 0;
}

u64 eer_big_add(void *to, const void *a, const void *b) {
    return big_add(EER_DATA(to), EER_DATA(a), EER_LENGTH(a), EER_DATA(b), EER_LENGTH(b));
}

void eer_big_subtract(void *to, const void *a, const void *b) {
    big_subtract(EER_DATA(to), EER_DATA(a), EER_LENGTH(a), EER_DATA(b), EER_LENGTH(b));
}

/* `a` is at least as long as `b`. `space` has 6n + 400 digits, where n is the length of `b`. It
 * is only used if `b` is long. */
void eer_big_multiply(void *to, const void *a, const void *b, void *space) {
    const u64 *x = EER_DATA(a), *y = EER_DATA(b);
    u64 *r = EER_DATA(to);
    i32 an = EER_LENGTH(a), bn = EER_LENGTH(b);
    if (bn < KARATSUBA) {
        big_multiply_plain(r, x, an, y, bn);
        return;
    }
    u64 *part = EER_DATA(space), *t = part + 2 * bn;
    memset(r, 0, (size_t) (an + bn) * 8);
    i32 at = 0;
    for (; an - at >= bn; at += bn) {
        big_multiply_same(part, x + at, y, bn, t);
        big_add(r + at, r + at, an + bn - at, part, 2 * bn);
    }
    if (at == an) return;
    /* What is left of the longer number is shorter than the other one. */
    for (; at < an; at++) {
        u64 carry = big_add_product(r + at, y, bn, x[at]);
        big_add(r + at + bn, r + at + bn, an - at, &carry, 1);
    }
}

/* `to` is as long as `a`, or one digit longer if the product may need it. */
void eer_big_multiplyBy(void *to, const void *a, u64 by) {
    const u64 *x = EER_DATA(a);
    u64 *r = EER_DATA(to), carry = 0;
    i32 n = EER_LENGTH(a);
    for (i32 i = 0; i < n; i++) {
        u128 product = (u128) x[i] * by + carry;
        r[i] = (u64) product;
        carry = (u64) (product >> 64);
    }
    if (EER_LENGTH(to) > n) r[n] = carry;
}

/* Divides two digits by one, where the quotient fits in one. */
static inline u64 big_divide_two(u64 high, u64 low, u64 by, u64 *rest) {
#ifdef __x86_64__
    u64 quotient;
    __asm__("divq %4" : "=a"(quotient), "=d"(*rest) : "0"(low), "1"(high), "r"(by) : "cc");
    return quotient;
#else
    u128 all = (u128) high << 64 | low;
    *rest = (u64) (all % by);
    return (u64) (all / by);
#endif
}

/* Returns the remainder. `to` may be `a`, or one digit shorter if that one would be 0. */
u64 eer_big_divideBy(void *to, const void *a, u64 by) {
    const u64 *x = EER_DATA(a);
    i32 n = EER_LENGTH(a);
    u64 *q = EER_DATA(to), rest = 0;
    if (EER_LENGTH(to) < n) rest = x[--n];
    for (i32 i = n - 1; i >= 0; i--) q[i] = big_divide_two(rest, x[i], by, &rest);
    return rest;
}

void eer_big_shiftLeft(void *to, const void *a, i32 by) {
    const u64 *x = EER_DATA(a);
    u64 *r = EER_DATA(to);
    i32 whole = by / 64, bits = by % 64, n = EER_LENGTH(a);
    memset(r, 0, (size_t) EER_LENGTH(to) * 8);
    for (i32 i = 0; i < n; i++) {
        r[i + whole] |= x[i] << bits;
        if (bits && x[i] >> (64 - bits)) r[i + whole + 1] = x[i] >> (64 - bits);
    }
}

/* `to` is `by / 64` digits shorter than `a`. */
void eer_big_shiftRight(void *to, const void *a, i32 by) {
    const u64 *x = (const u64 *) EER_DATA(a) + by / 64;
    u64 *r = EER_DATA(to);
    i32 bits = by % 64, n = EER_LENGTH(to);
    for (i32 i = 0; i < n; i++) {
        r[i] = x[i] >> bits;
        if (bits && i + 1 < n) r[i] |= x[i + 1] << (64 - bits);
    }
}

/* Knuth's algorithm D. `a` is longer than `b` by at least nothing, and `b` has two digits or more.
 * `quotient` has one digit more than the difference, and `rest` one more than `a`. */
void eer_big_divide(void *quotient, void *rest, const void *a, const void *b, void *space) {
    i32 an = EER_LENGTH(a), bn = EER_LENGTH(b);
    const u64 *x = EER_DATA(a), *y = EER_DATA(b);
    u64 *q = EER_DATA(quotient), *u = EER_DATA(rest), *v = EER_DATA(space);
    i32 bits = __builtin_clzll(y[bn - 1]);
    for (i32 i = bn - 1; i >= 0; i--) {
        v[i] = y[i] << bits | (bits && i ? y[i - 1] >> (64 - bits) : 0);
    }
    u[an] = bits ? x[an - 1] >> (64 - bits) : 0;
    for (i32 i = an - 1; i >= 0; i--) {
        u[i] = x[i] << bits | (bits && i ? x[i - 1] >> (64 - bits) : 0);
    }
    u64 first = v[bn - 1], second = v[bn - 2];
    for (i32 j = an - bn; j >= 0; j--) {
        u64 *part = u + j, guess, left;
        bool fits = true; /* whether `left` is a single digit */
        if (part[bn] >= first) {
            guess = ~0ull;
            left = part[bn - 1] + first;
            fits = left >= first;
        } else {
            guess = big_divide_two(part[bn], part[bn - 1], first, &left);
        }
        while (fits && (u128) guess * second > ((u128) left << 64 | part[bn - 2])) {
            guess--;
            left += first;
            fits = left >= first;
        }
        u64 carry = 0, borrow = 0;
        for (i32 i = 0; i < bn; i++) {
            u128 product = (u128) guess * v[i] + carry;
            carry = (u64) (product >> 64);
            u128 less = (u128) part[i] - (u64) product - borrow;
            part[i] = (u64) less;
            borrow = (u64) (less >> 64) & 1;
        }
        u128 less = (u128) part[bn] - carry - borrow;
        part[bn] = (u64) less;
        if ((u64) (less >> 64) & 1) {
            guess--;
            part[bn] += big_add(part, part, bn, v, bn);
        }
        q[j] = guess;
    }
    for (i32 i = 0; i < bn; i++) u[i] = u[i] >> bits | (bits ? u[i + 1] << (64 - bits) : 0);
    if (bits == 0) return;
    u[bn] = 0;
}

/* The largest power of a base that fits in one digit, and how many places that is. */
static u64 big_chunk(i32 base, i32 *places) {
    u64 power = (u64) base;
    for (*places = 1; power <= ~0ull / (u64) base; ++*places) power *= (u64) base;
    return power;
}

/* Writes a number that ends before `end` and starts at `start`, with zeros in front. Destroys it. */
void eer_big_encode(void *bytes, i32 start, i32 end, void *number, i32 base) {
    u8 *first = (u8 *) EER_DATA(bytes) + start, *p = (u8 *) EER_DATA(bytes) + end;
    u64 *x = EER_DATA(number);
    i32 n = EER_LENGTH(number), places;
    u64 chunk = big_chunk(base, &places);
    while (n > 0 && p > first) {
        u64 rest = 0;
        for (i32 i = n - 1; i >= 0; i--) x[i] = big_divide_two(rest, x[i], chunk, &rest);
        while (n > 0 && x[n - 1] == 0) n--;
        for (i32 i = 0; i < places && p > first; i++) {
            *--p = (u8) "0123456789abcdefghijklmnopqrstuvwxyz"[rest % (u64) base];
            rest /= (u64) base;
        }
    }
    while (p > first) *--p = '0';
}

/* Reads digits that are known to be right. The array starts with zeros. */
void eer_big_decode(void *to, const EerString *text, i32 from, i32 end, i32 base) {
    u64 *x = EER_DATA(to);
    i32 n = 0, places;
    big_chunk(base, &places);
    while (from < end) {
        i32 count = (end - from) % places;
        if (count == 0) count = places;
        u64 value = 0, power = 1;
        for (i32 i = 0; i < count; i++) {
            u8 c = text->data[from++];
            value = value * (u64) base + (c <= '9' ? c - '0' : (c | 32) - 'a' + 10);
            power *= (u64) base;
        }
        for (i32 i = 0; i < n; i++) {
            u128 sum = (u128) x[i] * power + value;
            x[i] = (u64) sum;
            value = (u64) (sum >> 64);
        }
        if (value) x[n++] = value;
    }
}

/* a * b % m, where both are smaller than m */
u64 eer_big_multiplyMod(u64 a, u64 b, u64 m) {
    u128 product = (u128) a * b;
    u64 rest;
    big_divide_two((u64) (product >> 64), (u64) product, m, &rest);
    return rest;
}

/* Montgomery's way to multiply: r = a * b / 2^(64n) modulo m, for numbers of n digits below m.
 * `inverse` is -1 / m modulo 2^64. `t` needs room for 2n digits. */
static void big_multiply_montgomery(u64 *r, const u64 *a, const u64 *b, const u64 *m, i32 n, u64 inverse, u64 *t) {
    memset(t, 0, (size_t) n * 8);
    u64 top = 0;
    for (i32 i = 0; i < n; i++) {
        u64 carry = big_add_product(t + i, a, n, b[i]);
        u64 more = big_add_product(t + i, m, n, t[i] * inverse);
        u128 sum = (u128) carry + more + top;
        t[i + n] = (u64) sum;
        top = (u64) (sum >> 64);
    }
    t += n;
    bool larger = top != 0;
    if (!larger) {
        i32 i = n - 1;
        while (i > 0 && t[i] == m[i]) i--;
        larger = t[i] >= m[i];
    }
    if (larger) big_subtract(r, t, n, m, n);
    else memcpy(r, t, (size_t) n * 8);
}

/* to = base^exponent modulo an odd m of n digits. `base` is below m, and `square` is 2^(128n) modulo m;
 * both and `to` have n digits. `space` has 19n. */
void eer_big_powMod(void *to, const void *base, const void *exponent, const void *modulus, const void *square, void *space) {
    const u64 *m = EER_DATA(modulus), *e = EER_DATA(exponent);
    u64 *r = EER_DATA(to), *power = EER_DATA(space);
    i32 n = EER_LENGTH(modulus);
    u64 *t = power + 16 * n, *one = t + 2 * n, inverse = m[0];
    for (int i = 0; i < 5; i++) inverse *= 2 - m[0] * inverse; /* twice as many right bits each time */
    inverse = -inverse;
    memset(one, 0, (size_t) n * 8);
    one[0] = 1;
    /* The powers 0 to 15 of the base. The exponent is read four bits at a time. */
    big_multiply_montgomery(power, one, EER_DATA(square), m, n, inverse, t);
    big_multiply_montgomery(power + n, EER_DATA(base), EER_DATA(square), m, n, inverse, t);
    for (i32 i = 2; i < 16; i++) big_multiply_montgomery(power + i * n, power + (i - 1) * n, power + n, m, n, inverse, t);
    memcpy(r, power, (size_t) n * 8);
    bool started = false;
    for (i32 i = EER_LENGTH(exponent) * 16 - 1; i >= 0; i--) {
        u64 part = e[i / 16] >> (i % 16 * 4) & 15;
        if (started) for (int k = 0; k < 4; k++) big_multiply_montgomery(r, r, r, m, n, inverse, t);
        if (part) big_multiply_montgomery(r, r, power + part * (u64) n, m, n, inverse, t);
        started |= part != 0;
    }
    big_multiply_montgomery(r, r, one, m, n, inverse, t);
}

/* Lehmer's part of Euclid's algorithm. Replaces a and b, where a >= b, by smaller numbers with the
 * same greatest common divisor: the highest digits tell the result of many divisions at once. Stops
 * when they no longer do. Both arrays have the same length. */
void eer_big_reduce(void *first, void *second) {
    u64 *a = EER_DATA(first), *b = EER_DATA(second);
    i32 n = EER_LENGTH(first);
    while (true) {
        while (n > 0 && a[n - 1] == 0) n--;
        if (n < 2) return;
        i32 bits = __builtin_clzll(a[n - 1]);
        i64 x = (i64) ((a[n - 1] << bits | (bits ? a[n - 2] >> (64 - bits) : 0)) >> 2);
        i64 y = (i64) ((b[n - 1] << bits | (bits ? b[n - 2] >> (64 - bits) : 0)) >> 2);
        i64 p = 1, q = 0, r = 0, s = 1;
        while (y + r != 0 && y + s != 0) {
            i64 times = (x + p) / (y + r);
            if (times != (x + q) / (y + s)) break;
            i64 next = p - times * r;
            p = r;
            r = next;
            next = q - times * s;
            q = s;
            s = next;
            next = x - times * y;
            x = y;
            y = next;
        }
        if (q == 0) return;
        __int128 carry_a = 0, carry_b = 0;
        for (i32 i = 0; i < n; i++) {
            u64 v = a[i], w = b[i];
            carry_a += (__int128) p * v + (__int128) q * w;
            carry_b += (__int128) r * v + (__int128) s * w;
            a[i] = (u64) carry_a;
            b[i] = (u64) carry_b;
            carry_a >>= 64;
            carry_b >>= 64;
        }
    }
}
