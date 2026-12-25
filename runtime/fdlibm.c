/* The functions of Java's Math that have to give the same digits everywhere. Java took them from
 * fdlibm, and so does this file; the C library rounds a little differently.
 *
 * ====================================================
 * Copyright (C) 1993, 2004 by Sun Microsystems, Inc. All rights reserved.
 *
 * Developed at SunSoft, a Sun Microsystems, Inc. business.
 * Permission to use, copy, modify, and distribute this
 * software is freely granted, provided that this notice
 * is preserved.
 * ====================================================
 */

#include "internal.h"

/* The upper and the lower half of the bits, which the functions often change on their own. */
static i32 high(f64 x) { return (i32) (eer_f64_bits(x) >> 32); }
static f64 with_high(f64 x, i32 h) { return eer_f64_of_bits((i64) ((u64) (u32) h << 32 | (u32) eer_f64_bits(x))); }
static f64 without_low(f64 x) { return eer_f64_of_bits(eer_f64_bits(x) & (i64) 0xFFFFFFFF00000000ull); }

static const f64 ln2_hi = 0.6931471803691238, ln2_lo = 1.9082149292705877e-10, inv_ln2 = 1.4426950408889634;
static const f64 pi_half = 1.5707963267948966, pi_half_lo = 6.123233995736766e-17;

f64 eer_Math_cbrt(f64 x) {
    if (x == 0 || x - x != 0) return x;
    f64 size = __builtin_fabs(x), t;
    if (size < 0x1p-1022) {
        t = 0x1p54 * size;
        t = with_high(t, high(t) / 3 + 696219795);
    } else {
        t = with_high(0, high(size) / 3 + 715094163);
    }
    f64 r = t * t / size, s = 0.5428571428571428 + r * t;
    t *= 0.35714285714285715 + 1.6071428571428572 / (s + 1.4142857142857144 + -0.7053061224489796 / s);
    t = without_low(t);
    t = with_high(t, high(t) + 1);
    s = t * t;
    r = size / s;
    r = (r - t) / (t + t + r);
    t = t + t * r;
    return x < 0 ? -t : t;
}

f64 eer_Math_hypot(f64 x, f64 y) {
    f64 a = __builtin_fabs(x), b = __builtin_fabs(y);
    if (a - a != 0 || b - b != 0) return a == __builtin_inf() || b == __builtin_inf() ? __builtin_inf() : a + b;
    if (b > a) {
        f64 c = a;
        a = b;
        b = c;
    }
    i32 ha = high(a), hb = high(b), k = 0;
    if (ha - hb > 0x3C00000) return a + b;
    if (ha > 0x5F300000) {
        ha -= 0x25800000;
        hb -= 0x25800000;
        a *= 0x1p-600;
        b *= 0x1p-600;
        k += 600;
    }
    if (hb < 0x20B00000) {
        if (b < 0x1p-1022) {
            if (b == 0) return a;
            b *= 0x1p1022;
            a *= 0x1p1022;
            k -= 1022;
        } else {
            ha += 0x25800000;
            hb += 0x25800000;
            a *= 0x1p600;
            b *= 0x1p600;
            k -= 600;
        }
    }
    f64 w = a - b;
    if (w > b) {
        f64 t1 = with_high(0, ha), t2 = a - t1;
        w = __builtin_sqrt(t1 * t1 - (b * -b - t2 * (a + t1)));
    } else {
        a = a + a;
        f64 y1 = with_high(0, hb), y2 = b - y1, t1 = with_high(0, ha + 0x100000), t2 = a - t1;
        w = __builtin_sqrt(t1 * y1 - (w * -w - (t1 * y2 + t2 * b)));
    }
    return k ? __builtin_ldexp(1, k) * w : w;
}

/* (asin(sqrt(t)) - sqrt(t)) / sqrt(t) */
static f64 asin_part(f64 t) {
    f64 p = t * (0.16666666666666666 + t * (-0.3255658186224009 + t * (0.20121253213486293
        + t * (-0.04005553450067941 + t * (7.915349942898145e-4 + t * 3.479331075960212e-5)))));
    f64 q = 1 + t * (-2.403394911734414 + t * (2.0209457602335057 + t * (-0.6882839716054533 + t * 0.07703815055590194)));
    return p / q;
}

f64 eer_Math_asin(f64 x) {
    f64 size = __builtin_fabs(x);
    if (!(size < 1)) return size == 1 ? x * pi_half + x * pi_half_lo : (x - x) / (x - x);
    if (size < 0.5) return size < 0x1p-27 ? x : x + x * asin_part(x * x);
    f64 t = (1 - size) * 0.5, r = asin_part(t), s = __builtin_sqrt(t);
    if (high(size) >= 0x3FEF3333) {
        t = pi_half - (2 * (s + s * r) - pi_half_lo);
    } else {
        f64 w = without_low(s), c = (t - w * w) / (s + w);
        f64 p = 2 * s * r - (pi_half_lo - 2 * c), q = pi_half / 2 - 2 * w;
        t = pi_half / 2 - (p - q);
    }
    return x > 0 ? t : -t;
}

f64 eer_Math_acos(f64 x) {
    f64 size = __builtin_fabs(x);
    if (!(size < 1)) return size == 1 ? (x > 0 ? 0 : 2 * pi_half + 2 * pi_half_lo) : (x - x) / (x - x);
    if (size < 0.5) {
        if (high(size) <= 0x3C600000) return pi_half + pi_half_lo;
        return pi_half - (x - (pi_half_lo - asin_part(x * x) * x));
    }
    f64 z = (1 - size) * 0.5, s = __builtin_sqrt(z), r = asin_part(z);
    if (x < 0) return 2 * pi_half - 2 * (s + (r * s - pi_half_lo));
    f64 df = without_low(s), c = (z - df * df) / (s + df);
    return 2 * (df + (r * s + c));
}

f64 eer_Math_atan(f64 x) {
    static const f64 hi[] = {0.4636476090008061, 0.7853981633974483, 0.982793723247329, 1.5707963267948966};
    static const f64 lo[] = {2.2698777452961687e-17, 3.061616997868383e-17, 1.3903311031230998e-17, 6.123233995736766e-17};
    static const f64 a[] = {0.3333333333333293, -0.19999999999876483, 0.14285714272503466, -0.11111110405462356,
        0.09090887133436507, -0.0769187620504483, 0.06661073137387531, -0.058335701337905735,
        0.049768779946159324, -0.036531572744216916, 0.016285820115365782};
    if (x != x) return x;
    f64 size = __builtin_fabs(x);
    bool negative = x < 0;
    i32 id = -1;
    if (size >= 0x1p66) return negative ? -hi[3] - lo[3] : hi[3] + lo[3];
    if (size < 0.4375) {
        if (size < 0x1p-29) return x;
    } else if (size < 0.6875) {
        id = 0;
        x = (2 * size - 1) / (2 + size);
    } else if (size < 1.1875) {
        id = 1;
        x = (size - 1) / (size + 1);
    } else if (size < 2.4375) {
        id = 2;
        x = (size - 1.5) / (1 + 1.5 * size);
    } else {
        id = 3;
        x = -1 / size;
    }
    f64 z = x * x, w = z * z;
    f64 s1 = z * (a[0] + w * (a[2] + w * (a[4] + w * (a[6] + w * (a[8] + w * a[10])))));
    f64 s2 = w * (a[1] + w * (a[3] + w * (a[5] + w * (a[7] + w * a[9]))));
    if (id < 0) return x - x * (s1 + s2);
    z = hi[id] - ((x * (s1 + s2) - lo[id]) - x);
    return negative ? -z : z;
}

f64 eer_Math_atan2(f64 y, f64 x) {
    static const f64 pi = 3.141592653589793, pi_lo = 1.2246467991473532e-16;
    if (x != x || y != y) return x + y;
    if (x == 1) return eer_Math_atan(y);
    bool left = eer_f64_bits(x) < 0, below = eer_f64_bits(y) < 0;
    f64 z;
    if (y == 0) {
        z = left ? pi : 0;
    } else if (x == 0) {
        z = pi_half;
    } else if (x - x != 0) {
        z = y - y != 0 ? (left ? 3 * (pi / 4) : pi / 4) : left ? pi : 0;
    } else if (y - y != 0) {
        z = pi_half;
    } else {
        i32 k = ((high(y) & 0x7FFFFFFF) - (high(x) & 0x7FFFFFFF)) >> 20;
        if (k > 60) z = pi_half + 0.5 * pi_lo;
        else if (left && k < -60) z = 0;
        else z = eer_Math_atan(__builtin_fabs(y / x));
        if (left) return below ? (z - pi_lo) - pi : pi - (z - pi_lo);
    }
    return below ? -z : z;
}

static f64 fd_exp(f64 x) {
    if (x != x) return x;
    if (x > 709.782712893384) return __builtin_inf();
    if (x < -745.1332191019411) return 0;
    f64 size = __builtin_fabs(x), hi = 0, lo = 0;
    i32 hx = high(size), k = 0;
    if (hx > 0x3FD62E42) {
        if (hx < 0x3FF0A2B2) k = x < 0 ? -1 : 1;
        else k = (i32) (inv_ln2 * x + (x < 0 ? -0.5 : 0.5));
        hi = x - k * ln2_hi;
        lo = k * ln2_lo;
        x = hi - lo;
    } else if (hx < 0x3E300000) {
        return 1 + x;
    }
    f64 t = x * x;
    f64 c = x - t * (0.16666666666666602 + t * (-0.0027777777777015593 + t * (6.613756321437934e-5
        + t * (-1.6533902205465252e-6 + t * 4.1381367970572385e-8))));
    if (k == 0) return 1 - (x * c / (c - 2) - x);
    f64 y = 1 - ((lo - x * c / (2 - c)) - hi);
    if (k >= -1021) return with_high(y, high(y) + k * 0x100000);
    return with_high(y, high(y) + (k + 1000) * 0x100000) * 0x1p-1000;
}

f64 eer_Math_expm1(f64 x) {
    if (x != x) return x;
    bool negative = x < 0;
    i32 hx = high(__builtin_fabs(x)), k = 0;
    if (x > 709.782712893384) return __builtin_inf();
    if (negative && hx >= 0x4043687A) return -1;
    f64 c = 0;
    if (hx > 0x3FD62E42) {
        if (hx < 0x3FF0A2B2) k = negative ? -1 : 1;
        else k = (i32) (inv_ln2 * x + (negative ? -0.5 : 0.5));
        f64 hi = x - k * ln2_hi, lo = k * ln2_lo;
        x = hi - lo;
        c = (hi - x) - lo;
    } else if (hx < 0x3C900000) {
        return x;
    }
    f64 hfx = 0.5 * x, hxs = x * hfx;
    f64 r1 = 1 + hxs * (-0.03333333333333313 + hxs * (0.0015873015872548146 + hxs * (-7.93650757867488e-5
        + hxs * (4.008217827329362e-6 + hxs * -2.0109921818362437e-7))));
    f64 t = 3 - r1 * hfx, e = hxs * ((r1 - t) / (6 - x * t)), y;
    if (k == 0) return x - (x * e - hxs);
    e = x * (e - c) - c;
    e -= hxs;
    if (k == -1) return 0.5 * (x - e) - 0.5;
    if (k == 1) return x < -0.25 ? -2 * (e - (x + 0.5)) : 1 + 2 * (x - e);
    if (k <= -2 || k > 56) {
        y = 1 - (e - x);
        return with_high(y, high(y) + k * 0x100000) - 1;
    }
    if (k < 20) {
        y = with_high(0, 0x3FF00000 - (0x200000 >> k)) - (e - x);
    } else {
        y = x - (e + with_high(0, (0x3FF - k) << 20));
        y += 1;
    }
    return with_high(y, high(y) + k * 0x100000);
}

/* The common end of both logarithms: z * (2/3 + z * (2/5 + ...)) for z = s * s */
static f64 log_odd(f64 z) {
    return z * (0.6666666666666735 + z * (0.3999999999940942 + z * (0.2857142874366239 + z * (0.22222198432149784
        + z * (0.1818357216161805 + z * (0.15313837699209373 + z * 0.14798198605116586))))));
}

f64 eer_Math_log1p(f64 x) {
    if (x != x || x == __builtin_inf()) return x;
    if (x <= -1) return x == -1 ? -__builtin_inf() : __builtin_nan("");
    f64 size = __builtin_fabs(x), f = 0, c = 0;
    i32 hx = high(x), k = 1, hu = 0;
    if (hx < 0x3FDA827A) {
        if (size < 0x1p-29) return size < 0x1p-54 ? x : x - x * x * 0.5;
        if (hx > 0 || hx <= (i32) 0xBFD2BEC3) {
            k = 0;
            f = x;
            hu = 1;
        }
    }
    if (k) {
        bool is_large = hx >= 0x43400000;
        f64 u = is_large ? x : 1 + x;
        hu = high(u);
        k = (hu >> 20) - 1023;
        if (!is_large) c = (k > 0 ? 1 - (u - x) : x - (u - 1)) / u;
        hu &= 0xFFFFF;
        if (hu < 0x6A09E) {
            u = with_high(u, hu | 0x3FF00000);
        } else {
            k++;
            u = with_high(u, hu | 0x3FE00000);
            hu = (0x100000 - hu) >> 2;
        }
        f = u - 1;
    }
    f64 half = 0.5 * f * f;
    if (hu == 0) {
        if (f == 0) return k == 0 ? 0 : k * ln2_hi + (c + k * ln2_lo);
        f64 r = half * (1 - 0.66666666666666666 * f);
        return k == 0 ? f - r : k * ln2_hi - ((r - (k * ln2_lo + c)) - f);
    }
    f64 s = f / (2 + f), r = log_odd(s * s);
    if (k == 0) return f - (half - s * (half + r));
    return k * ln2_hi - ((half - (s * (half + r) + (k * ln2_lo + c))) - f);
}

f64 eer_StrictMath_log(f64 x) {
    if (x != x || x == __builtin_inf()) return x;
    if (x <= 0) return x == 0 ? -__builtin_inf() : __builtin_nan("");
    i32 k = 0;
    if (x < 0x1p-1022) {
        k = -54;
        x *= 0x1p54;
    }
    i32 hx = high(x);
    k += (hx >> 20) - 1023;
    hx &= 0xFFFFF;
    i32 i = (hx + 0x95F64) & 0x100000;
    x = with_high(x, hx | (i ^ 0x3FF00000));
    k += i >> 20;
    f64 f = x - 1;
    if ((0xFFFFF & (2 + hx)) < 3) {
        if (f == 0) return k == 0 ? 0 : k * ln2_hi + k * ln2_lo;
        f64 r = f * f * (0.5 - 0.33333333333333333 * f);
        return k == 0 ? f - r : k * ln2_hi - ((r - k * ln2_lo) - f);
    }
    f64 s = f / (2 + f), z = s * s, w = z * z;
    f64 t1 = w * (0.3999999999940942 + w * (0.22222198432149784 + w * 0.15313837699209373));
    f64 t2 = z * (0.6666666666666735 + w * (0.2857142874366239 + w * (0.1818357216161805 + w * 0.14798198605116586)));
    f64 r = t2 + t1;
    if (((hx - 0x6147A) | (0x6B851 - hx)) > 0) {
        f64 half = 0.5 * f * f;
        return k == 0 ? f - (half - s * (half + r)) : k * ln2_hi - ((half - (s * (half + r) + k * ln2_lo)) - f);
    }
    return k == 0 ? f - s * (f - r) : k * ln2_hi - ((s * (f - r) - k * ln2_lo) - f);
}

f64 eer_Math_sinh(f64 x) {
    if (x - x != 0) return x;
    f64 size = __builtin_fabs(x), half = x < 0 ? -0.5 : 0.5;
    if (size < 22) {
        if (size < 0x1p-28) return x;
        f64 t = eer_Math_expm1(size);
        return size < 1 ? half * (2 * t - t * t / (t + 1)) : half * (t + t / (t + 1));
    }
    if (high(size) < 0x40862E42) return half * fd_exp(size);
    if (size > 710.4758600739439) return x * __builtin_inf();
    f64 w = fd_exp(0.5 * size);
    return half * w * w;
}

f64 eer_Math_cosh(f64 x) {
    if (x - x != 0) return x * x;
    f64 size = __builtin_fabs(x);
    if (high(size) < 0x3FD62E43) {
        f64 t = eer_Math_expm1(size), w = 1 + t;
        return size < 0x1p-55 ? w : 1 + t * t / (w + w);
    }
    if (size < 22) {
        f64 t = fd_exp(size);
        return 0.5 * t + 0.5 / t;
    }
    if (high(size) < 0x40862E42) return 0.5 * fd_exp(size);
    if (size > 710.4758600739439) return __builtin_inf();
    f64 w = fd_exp(0.5 * size);
    return 0.5 * w * w;
}

f64 eer_Math_tanh(f64 x) {
    if (x != x) return x;
    f64 size = __builtin_fabs(x), z = 1;
    if (size < 0x1p-55) return x * (1 + x);
    if (size < 22) {
        f64 t = eer_Math_expm1(size >= 1 ? 2 * size : -2 * size);
        z = size >= 1 ? 1 - 2 / (t + 2) : -t / (t + 2);
    }
    return x < 0 ? -z : z;
}
