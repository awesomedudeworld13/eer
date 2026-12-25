/* Shared by the files of the runtime, but not visible to compiled programs. */
#ifndef EER_INTERNAL_H
#define EER_INTERNAL_H

#include "eer_rt.h"
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

EER_NORETURN void eer_throw_string_index(i32 index, i32 length);

/* number.c: these write text without a zero at the end and return its length. */
#define EER_NUMBER_MAX 32
i32 eer_format_i64(char *out, i64 v);
i32 eer_format_u64(char *out, u64 v);
i32 eer_format_f64(char *out, f64 v);
i32 eer_format_f32(char *out, f32 v);

/* string.c */
EerString *eer_string_alloc(i32 size, i32 length);
EerString *eer_string_from(const char *utf8);
EerString *eer_string_of(const char *utf8, i32 size);
/* Writes a character as UTF-8 and returns the number of bytes, at most 4. */
i32 eer_utf8_encode(char *out, u32 c);

#endif
