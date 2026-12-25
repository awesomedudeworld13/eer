/* The parts of the Eer runtime that compiled programs use directly.
 * Everything here is small enough to be worth inlining; the rest is in the .c files. */
#ifndef EER_RT_H
#define EER_RT_H

#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>

typedef int8_t i8;
typedef int16_t i16;
typedef int32_t i32;
typedef int64_t i64;
typedef uint8_t u8;
typedef uint16_t u16;
typedef uint32_t u32;
typedef uint64_t u64;
typedef float f32;
typedef double f64;

#define EER_LIKELY(x) __builtin_expect(!!(x), 1)
#define EER_UNLIKELY(x) __builtin_expect(!!(x), 0)
#define EER_INLINE static inline __attribute__((always_inline, unused))
#define EER_COLD __attribute__((cold, noinline))
#define EER_NORETURN __attribute__((cold, noinline, noreturn))

/* C names have a leading underscore on some systems. */
#define EER_STR2(x) #x
#define EER_STR(x) EER_STR2(x)
#define EER_SYMBOL EER_STR(__USER_LABEL_PREFIX__)

/* ----- strings ----- */

/* Text is stored as UTF-8 and ends with a zero byte, so C can read it directly. */
typedef struct EerString {
    const void *type;
    /* The number of characters in the upper half, the number of bytes in the lower half.
     * No Eer type is stored as `long long`, so the C compiler knows that writing to an array
     * or field never changes it, and keeps it in a register. */
    long long lens;
    i32 hash;
    u8 data[];
} EerString;

EER_INLINE i32 eer_string_size(const EerString *s) { return (i32) s->lens; }
EER_INLINE i32 eer_string_length(const EerString *s) { return (i32) (s->lens >> 32); }

#define EER_LENS(length, size) (((long long) (length) << 32) | (size))
#define EER_LITERAL(length, size, hash, text) {NULL, EER_LENS(length, size), hash, text}

bool eer_string_equals_slow(const EerString *a, const EerString *b);

EER_INLINE bool eer_string_equals(const EerString *a, const EerString *b) {
    if (a == b) return true;
    if (!a || !b || a->lens != b->lens) return false;
    return eer_string_equals_slow(a, b);
}

/* One piece of text to join or print: a string, or a value that is written out as text. */
typedef struct EerPart {
    enum { EER_BOOL, EER_CHAR, EER_LONG, EER_ULONG, EER_FLOAT, EER_DOUBLE, EER_STRING } kind;
    union {
        i64 l;
        u64 u;
        f64 d;
        f32 f;
        const EerString *s;
    } v;
} EerPart;

#define EER_PART_BOOL(x) {EER_BOOL, {.l = (x)}}
#define EER_PART_CHAR(x) {EER_CHAR, {.l = (x)}}
#define EER_PART_LONG(x) {EER_LONG, {.l = (x)}}
#define EER_PART_ULONG(x) {EER_ULONG, {.u = (x)}}
#define EER_PART_FLOAT(x) {EER_FLOAT, {.f = (x)}}
#define EER_PART_DOUBLE(x) {EER_DOUBLE, {.d = (x)}}
#define EER_PART_STRING(x) {EER_STRING, {.s = (x)}}

EerString *eer_concat(const EerPart *parts, i32 n);
/* `sep` and `end` may be NULL for a space and a line break. */
void eer_print(const EerPart *parts, i32 n, const EerString *sep, const EerString *end);

/* ----- failures ----- */

EER_NORETURN void eer_throw_div_zero(void);
EER_NORETURN void eer_assert_failed(const char *text, const EerString *message);

/* ----- arithmetic that C leaves undefined ----- */

#define EER_SIGNED_DIV(bits)                                                    \
    EER_INLINE i##bits eer_div_i##bits(i##bits a, i##bits b) {                  \
        if (EER_UNLIKELY(b == 0)) eer_throw_div_zero();                         \
        /* The smallest number divided by -1 does not fit; it wraps around. */  \
        if (EER_UNLIKELY(b == -1)) return (i##bits) -(u##bits) a;               \
        return a / b;                                                           \
    }                                                                           \
    EER_INLINE i##bits eer_rem_i##bits(i##bits a, i##bits b) {                  \
        if (EER_UNLIKELY(b == 0)) eer_throw_div_zero();                         \
        if (EER_UNLIKELY(b == -1)) return 0;                                    \
        return a % b;                                                           \
    }
#define EER_UNSIGNED_DIV(bits)                                                  \
    EER_INLINE u##bits eer_div_u##bits(u##bits a, u##bits b) {                  \
        if (EER_UNLIKELY(b == 0)) eer_throw_div_zero();                         \
        return a / b;                                                           \
    }                                                                           \
    EER_INLINE u##bits eer_rem_u##bits(u##bits a, u##bits b) {                  \
        if (EER_UNLIKELY(b == 0)) eer_throw_div_zero();                         \
        return a % b;                                                           \
    }
EER_SIGNED_DIV(32)
EER_SIGNED_DIV(64)
EER_UNSIGNED_DIV(32)
EER_UNSIGNED_DIV(64)

EER_INLINE f64 eer_fmod(f64 a, f64 b) { return __builtin_fmod(a, b); }
EER_INLINE f32 eer_fmodf(f32 a, f32 b) { return __builtin_fmodf(a, b); }

/* Numbers that are too large become the largest possible one, and NaN becomes 0. */
EER_INLINE i32 eer_f64_to_i32(f64 x) {
    if (EER_LIKELY(x > -2147483649.0 && x < 2147483648.0)) return (i32) x;
    return x != x ? 0 : x < 0 ? INT32_MIN : INT32_MAX;
}
EER_INLINE i64 eer_f64_to_i64(f64 x) {
    if (EER_LIKELY(x >= -9223372036854775808.0 && x < 9223372036854775808.0)) return (i64) x;
    return x != x ? 0 : x < 0 ? INT64_MIN : INT64_MAX;
}
EER_INLINE u32 eer_f64_to_u32(f64 x) {
    if (EER_LIKELY(x > -1.0 && x < 4294967296.0)) return (u32) x;
    return x > 0 ? UINT32_MAX : 0;
}
EER_INLINE u64 eer_f64_to_u64(f64 x) {
    if (EER_LIKELY(x > -1.0 && x < 18446744073709551616.0)) return (u64) x;
    return x > 0 ? UINT64_MAX : 0;
}

/* The compiled program. */
i32 eer_start(void);

#endif
