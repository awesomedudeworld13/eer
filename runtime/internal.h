/* Shared by the files of the runtime, but not visible to compiled programs. */
#ifndef EER_INTERNAL_H
#define EER_INTERNAL_H

#include "eer_rt.h"
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

/* number.c: these write text without a zero at the end and return its length. */
#define EER_NUMBER_MAX 32
i32 eer_format_i64(char *out, i64 v);
i32 eer_format_u64(char *out, u64 v);
/* The number `digits * 10^exponent`. Tells whether it is certain, which it nearly always is. */
bool eer_decimal_to_f64(u64 digits, i32 exponent, f64 *out);
i32 eer_format_f64(char *out, f64 v);
i32 eer_format_f32(char *out, f32 v);
/* The shortest decimal digits of a finite number that is not negative. It is 0.d1d2d3... * 10^point. */
i32 eer_digits_f64(char *digits, f64 v, i32 *point);
/* format.c: hexadecimal, as in `0x1.8p3` */
i32 eer_format_hex(char *out, f64 v);

/* unicode.c: bits of eer_char_flags, which the class Character uses, too */
enum { EER_CHAR_LOWER = 1, EER_CHAR_UPPER = 2, EER_CHAR_ALPHABETIC = 4, EER_CHAR_IDEOGRAPHIC = 8, EER_CHAR_MIRRORED = 16 };

/* string.c */
EerString *eer_string_alloc(i32 size, i32 length);
EerString *eer_string_from(const char *utf8);
EerString *eer_string_of(const char *utf8, i32 size);
/* The same for bytes that may not be correct UTF-8. */
EerString *eer_string_checked(const char *utf8, i32 size);
/* Writes a character as UTF-8 and returns the number of bytes, at most 4. */
i32 eer_utf8_encode(char *out, u32 c);

#endif
