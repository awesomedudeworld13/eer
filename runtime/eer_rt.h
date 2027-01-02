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
/* For what several parts of a large program use. */
#define EER_HIDDEN __attribute__((visibility("hidden")))
/* Equal calls stay apart, because each has a line of its own. gcc has flags for this. */
#if defined(__has_attribute) && __has_attribute(nomerge)
#define EER_NORETURN __attribute__((cold, noinline, noreturn, nomerge))
#else
#define EER_NORETURN __attribute__((cold, noinline, noreturn))
#endif

/* C names have a leading underscore on some systems. */
#define EER_STR2(x) #x
#define EER_STR(x) EER_STR2(x)
#define EER_SYMBOL EER_STR(__USER_LABEL_PREFIX__)

/* ----- objects ----- */

enum {
    EER_KIND_OBJECT,       /* references at the offsets in `refs` */
    EER_KIND_STRING,       /* no references */
    EER_KIND_ARRAY,        /* elements without references */
    EER_KIND_REF_ARRAY,    /* every element is a reference */
    EER_KIND_STRUCT_ARRAY, /* every element has references at the offsets in `refs` */
    EER_KIND_CONSERVATIVE, /* any word may be a reference */
};

/* Every object starts with a pointer to one of these. */
typedef struct EerType {
    const char *name;
    const char *package; /* what Java writes before the name: "java.lang." */
    u32 size;        /* bytes of the fixed part, with the pointer to the type */
    u32 elem_size;   /* arrays: bytes per element */
    u8 kind;
    void (*share)(void *elements, i64 n); /* called for copies of elements, or of an object, that have a `string` */
    u32 elem_test;   /* arrays: elements must have this bit of `is`, counted from 1; 0 if all fit */
    u32 ref_count;   /* length of `refs` */
    const u32 *refs; /* offsets in the object or, for arrays, in one element */
    const u32 *is;   /* one bit for each class that the program tests objects for */
#ifdef EER_DEBUG
    const struct EerShape *shape;
#endif
    void (*methods[])(void); /* the version of each virtual method */
} EerType;

#define EER_TYPE(object) (*(const EerType *const *) (object))

/* Elements begin at offset 16. No Eer type is stored as `long long`, so the C compiler knows
 * that writing to an element or a field never changes a length, and keeps it in a register. */
typedef struct EerArray {
    const EerType *type;
    long long length;
} EerArray;

#define EER_DATA(array) ((void *) ((char *) (array) + sizeof(EerArray)))
#define EER_LENGTH(array) ((i32) ((const EerArray *) (array))->length)
EER_INLINE i32 eer_len(const void *array) { return EER_LIKELY(array != NULL) ? EER_LENGTH(array) : 0; }

/* Memory that may be used as another type at the same time. */
#define EER_ANY __attribute__((may_alias))

/* An element sits in a struct of its own, which tells the C compiler that it is no field. */
#define EER_ELEM(T, name) struct E_##name { T v; };
#define EER_AT(name, array, i) (((struct E_##name *) EER_DATA(array))[(size_t) (u32) (i)].v)

/* The same for a 64-bit index that is known to be right. */
#define EER_AT_KNOWN(name, array, i) (((struct E_##name *) EER_DATA(array))[i].v)

/* Numbers that can be `null`. */
#define EER_NULLABLE(T)            \
    typedef struct T##n {          \
        T value;                   \
        bool present;              \
    } T##n;                        \
    EER_ELEM(T, T)                 \
    EER_ELEM(T##n, T##n)
EER_NULLABLE(i8)
EER_NULLABLE(i16)
EER_NULLABLE(i32)
EER_NULLABLE(i64)
EER_NULLABLE(u8)
EER_NULLABLE(u16)
EER_NULLABLE(u32)
EER_NULLABLE(u64)
EER_NULLABLE(f32)
EER_NULLABLE(f64)
typedef struct booln { bool value, present; } booln;
EER_ELEM(bool, bool)
EER_ELEM(booln, booln)
EER_ELEM(void *, ref)

#include "memory.h" /* eer_new and eer_new_array */

/* Makes an array for `new int[length]`, where the length comes from the program. */
void *eer_make_array(const EerType *type, i32 length);
/* `new int[a][b]` */
void *eer_make_arrays(const EerType *const *types, const i32 *lengths, i32 n);

/* ----- strings ----- */

/* Text is stored as UTF-8 and ends with a zero byte, so C can read it directly. */
typedef struct EerString {
    const EerType *type;
    /* The number of characters in the upper half, the number of bytes in the lower half. */
    long long lens;
    i32 hash; /* 0 if it is not known yet */
    u8 data[];
} EerString;

extern const EerType eer_string_type; /* in the compiled program */

EER_INLINE i32 eer_string_size(const EerString *s) { return (i32) s->lens; }
EER_INLINE i32 eer_string_length(const EerString *s) { return (i32) (s->lens >> 32); }

/* How many zero bytes follow a text that is not ASCII. */
#define EER_MARK_SIZE 24
#define EER_LENS(length, size) (((long long) (length) << 32) | (size))
#define EER_LITERAL(length, size, hash, text) {&eer_string_type, EER_LENS(length, size), hash, text}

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

/* Writes to the output (1) or the error output (2), with a line break if `line` is true. */
void eer_write_text(i32 file, const EerString *s, bool line);
void eer_write_long(i32 file, i64 v, bool line);
void eer_write_double(i32 file, f64 v, bool line);
void eer_flush(i32 file);
bool eer_is_terminal(i32 file);

/* ----- failures ----- */

/* A `try` that is running. The registers say where to go on if something is thrown. */
#if defined(__x86_64__) && defined(_WIN32)
typedef void *EerRegisters[30];
#elif defined(__x86_64__)
typedef void *EerRegisters[8];
#elif defined(__aarch64__)
typedef void *EerRegisters[21];
#else
#include <setjmp.h>
typedef jmp_buf EerRegisters;
#define eer_save_registers(registers) setjmp(registers)
#define eer_restore_registers(registers) longjmp(registers, 1)
#endif

typedef struct EerTry {
    EerRegisters registers;
    struct EerTry *next; /* the one around it */
    void *exception;
#ifdef EER_DEBUG
    struct EerFrame *frames;
#endif
} EerTry;

extern _Thread_local EerTry *eer_tries;

#ifdef EER_DEBUG
#include "debug.h"
#endif

EER_INLINE void eer_begin_try(EerTry *t) {
#ifdef EER_DEBUG
    t->frames = eer_frames;
#endif
    t->next = eer_tries;
    eer_tries = t;
}
EER_INLINE void eer_end_try(const EerTry *t) { eer_tries = t->next; }

#ifndef eer_save_registers
/* Returns 0 at first, and 1 when something was thrown. */
int eer_save_registers(EerRegisters registers) __attribute__((returns_twice));
EER_NORETURN void eer_restore_registers(EerRegisters registers);
#endif

EER_NORETURN void eer_throw(void *exception);
/* `message` says what does not work, and why. */
EER_NORETURN void eer_throw_null(const char *message);
/* An array that is `null` ends up here too; `what` is how the program calls it. */
EER_NORETURN void eer_throw_index(const void *array, i32 index, const char *what);
/* The same for one that is stored in place. */
EER_NORETURN void eer_throw_index_of(i32 index, i32 length);
EER_NORETURN void eer_throw_cast(const void *object, const char *to);
EER_NORETURN void eer_throw_store(const void *object);
/* A `Shape[]` may in fact be a `Circle[]`, which only takes circles. */
EER_INLINE void eer_check_store(const void *array, const void *object) {
    u32 test = object ? EER_TYPE(array)->elem_test : 0;
    if (test && EER_UNLIKELY(!(EER_TYPE(object)->is[(test - 1) / 32] >> (test - 1) % 32 & 1))) eer_throw_store(object);
}
EER_NORETURN void eer_assert_failed(const char *text, const EerString *message);

/* These are written in Eer, see the class `Failure`. */
EER_NORETURN void eer_fail_division(void);
EER_NORETURN void eer_fail_null(EerString *message);
EER_NORETURN void eer_fail_index(i32 index, i32 length);
EER_NORETURN void eer_fail_position(i32 index, i32 length);
EER_NORETURN void eer_fail_range(i32 from, i32 to, i32 length);
EER_NORETURN void eer_fail_cast(EerString *from, EerString *to);
EER_NORETURN void eer_fail_store(void *value);
EER_NORETURN void eer_fail_size(i32 length);
EER_NORETURN void eer_fail_assertion(EerString *message);
EER_NORETURN void eer_fail_copy(void *from, i32 at, i32 length, void *to, i32 to_at, i32 to_length, i32 count);
EER_NORETURN void eer_fail_copy_type(void *from, void *to);
EER_NORETURN void eer_fail_stack(void);
EER_NORETURN void eer_fail_memory(void);
void eer_uncaught(void *exception);

/* Where a new exception was made, as an array of return addresses with the type of `like`. */
void *eer_Trace_calls(void *like);
/* What they stand for: a line `name \t file \t line` for each call that is worth showing. */
EerString *eer_Trace_describe(void *calls);
extern const char eer_function_names[]; /* in the compiled program */

EER_NORETURN void eer_System_exit(i32 code);

/* ----- arithmetic that C leaves undefined ----- */

#define EER_SIGNED_DIV(bits)                                                    \
    EER_INLINE i##bits eer_div_i##bits(i##bits a, i##bits b) {                  \
        if (EER_UNLIKELY(b == 0)) eer_fail_division();                         \
        /* The smallest number divided by -1 does not fit; it wraps around. */  \
        if (EER_UNLIKELY(b == -1)) return (i##bits) -(u##bits) a;               \
        return a / b;                                                           \
    }                                                                           \
    EER_INLINE i##bits eer_rem_i##bits(i##bits a, i##bits b) {                  \
        if (EER_UNLIKELY(b == 0)) eer_fail_division();                         \
        if (EER_UNLIKELY(b == -1)) return 0;                                    \
        return a % b;                                                           \
    }
#define EER_UNSIGNED_DIV(bits)                                                  \
    EER_INLINE u##bits eer_div_u##bits(u##bits a, u##bits b) {                  \
        if (EER_UNLIKELY(b == 0)) eer_fail_division();                         \
        return a / b;                                                           \
    }                                                                           \
    EER_INLINE u##bits eer_rem_u##bits(u##bits a, u##bits b) {                  \
        if (EER_UNLIKELY(b == 0)) eer_fail_division();                         \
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

/* ----- functions of the standard library that are written in C ----- */

EerString *eer_Object_className(const void *o);
EerString *eer_Object_packageName(const void *o);
void *eer_Object_copy(const void *o);
EER_INLINE i32 eer_Object_identity(const void *o) {
    u64 a = (u64) (uintptr_t) o >> 3;
    return (i32) ((a * 0x9E3779B97F4A7C15ull) >> 33);
}

EER_INLINE i32 eer_String_length(const EerString *s) { return eer_string_length(s); }
EER_INLINE i32 eer_String_byteSize(const EerString *s) { return eer_string_size(s); }
EER_INLINE i32 eer_String_byteAt(const EerString *s, i32 i) { return s->data[i]; }
u32 eer_string_char_at(const EerString *s, i32 i);
#define EER_IS_ASCII(s) (eer_string_length(s) == eer_string_size(s))
EER_INLINE u32 eer_String_charAt(const EerString *s, i32 i) {
    if (EER_LIKELY((u32) i < (u32) eer_string_length(s) && eer_string_length(s) == eer_string_size(s))) {
        return s->data[i];
    }
    return eer_string_char_at(s, i);
}
i32 eer_String_hashCode(EerString *s);
EER_INLINE bool eer_String_isEqual(const EerString *a, const EerString *b) { return eer_string_equals(a, b); }
i32 eer_String_compareTo(const EerString *a, const EerString *b);
EerString *eer_String_slice(const EerString *s, i32 from, i32 to);
i32 eer_String_find(const EerString *s, const EerString *part, i32 from);
i32 eer_String_findLast(const EerString *s, const EerString *part, i32 from);
bool eer_String_hasAt(const EerString *s, const EerString *part, i32 at);
bool eer_String_endsWith(const EerString *s, const EerString *end);
EerString *eer_String_upper(const EerString *s);
EerString *eer_String_lower(const EerString *s);
i32 eer_String_findChar(const EerString *s, u32 c, i32 from);
i32 eer_String_findLastChar(const EerString *s, u32 c, i32 from);
EerString *eer_String_swap(const EerString *s, u32 from, u32 to);
EerString *eer_String_strip(const EerString *s, i32 sides, bool trim);
bool eer_String_isBlank(const EerString *s);
EerString *eer_String_times(const EerString *s, i32 count);
void eer_String_copyChars(const EerString *s, i32 from, i32 to, void *chars, i32 at);
EerString *eer_String_ofChars(const void *chars, i32 from, i32 count);
EerString *eer_String_fromOutside(const void *bytes, i32 from, i32 to);
i32 eer_bytes_position(const void *bytes, i32 size, i32 count, i32 index, i64 mark);
u32 eer_bytes_decode(const void *bytes, i32 at);
void eer_bytes_reverse(void *bytes, i32 size, bool ascii);
i32 eer_bytes_find(const void *bytes, i32 size, i32 from, const EerString *part);
i32 eer_bytes_findLast(const void *bytes, i32 size, i32 from, const EerString *part);
bool eer_bytes_same(const void *a, i32 size, const void *b, i32 other_size);
bool eer_bytes_are(const void *bytes, i32 size, const EerString *text);
i32 eer_bytes_hash(const void *bytes, i32 size);
i32 eer_String_findLineEnd(const EerString *s, i32 from);
i32 eer_String_compareParts(const EerString *a, i32 a_at, const EerString *b, i32 b_at, i32 count, bool fold);
i32 eer_String_byteOf(const EerString *s, i32 index);
EerString *eer_String_replaceAllText(const EerString *s, const EerString *from, const EerString *to);
EerString *eer_String_fromBytes(const void *bytes, i32 from, i32 to);
/* Copies up to 16 bytes, without the call that `memcpy` needs for a size that is not constant. */
EER_INLINE void eer_copy_short(u8 *to, const u8 *from, size_t size) {
    if (size >= 8) {
        u64 a, b;
        __builtin_memcpy(&a, from, 8);
        __builtin_memcpy(&b, from + size - 8, 8);
        __builtin_memcpy(to, &a, 8);
        __builtin_memcpy(to + size - 8, &b, 8);
    } else if (size >= 4) {
        u32 a, b;
        __builtin_memcpy(&a, from, 4);
        __builtin_memcpy(&b, from + size - 4, 4);
        __builtin_memcpy(to, &a, 4);
        __builtin_memcpy(to + size - 4, &b, 4);
    } else if (size) {
        u8 a = from[0], b = from[size / 2], c = from[size - 1];
        to[0] = a;
        to[size / 2] = b;
        to[size - 1] = c;
    }
}

void eer_string_copy_bytes(const EerString *s, void *to, i32 at);
EER_INLINE void eer_String_copyBytes(const EerString *s, void *to, i32 at) {
    i32 size = eer_string_size(s);
    if (EER_LIKELY(size <= 16 && at >= 0 && at <= EER_LENGTH(to) - size)) {
        eer_copy_short((u8 *) EER_DATA(to) + at, s->data, (size_t) size);
    } else {
        eer_string_copy_bytes(s, to, at);
    }
}
void eer_String_copyPart(const EerString *s, i32 from, i32 to, void *bytes, i32 at);
/* These write into an array of bytes that is large enough, and return how many bytes they wrote. */
i32 eer_char_encode(void *to, i32 at, u32 c);
i32 eer_long_encode(void *to, i32 at, i64 v);
i32 eer_ulong_encode(void *to, i32 at, u64 v);
i32 eer_double_encode(void *to, i32 at, f64 v);
i32 eer_float_encode(void *to, i32 at, f32 v);
i32 eer_String_countChars(const void *bytes, i32 from, i32 to);
void eer_write_bytes(i32 file, const void *bytes, i32 size);
void eer_write_part(i32 file, const void *bytes, i32 from, i32 size);

/* ----- class Disk ----- */

i32 eer_Disk_open(EerString *path, i32 how);
i32 eer_Disk_read(i32 file, void *bytes, i32 from, i32 count);
i32 eer_Disk_write(i32 file, void *bytes, i32 from, i32 count);
i32 eer_Disk_close(i32 file);
i32 eer_Disk_kind(EerString *path);
bool eer_Disk_isWindows(void);
void eer_Disk_random(void *bytes);
i64 eer_Disk_size(EerString *path);
i64 eer_Disk_modified(EerString *path);
i32 eer_Disk_remove(EerString *path);
i32 eer_Disk_makeDirectory(EerString *path);
i32 eer_Disk_rename(EerString *from, EerString *to);
i32 eer_Disk_list(EerString *path, void *names);
EerString *eer_Disk_reason(i32 error);
EerString *eer_Disk_current(void);

/* ----- class Web ----- */

i64 eer_Web_send(EerString *url, EerString *method, EerString *headers, void *body, bool has_body, i32 timeout);
i32 eer_Web_error(i64 answer);
i32 eer_Web_status(i64 answer);
i32 eer_Web_size(i64 answer, i32 part);
void eer_Web_copy(i64 answer, i32 part, void *to);
void eer_Web_free(i64 answer);

/* ----- class Sockets ----- */

i32 eer_Sockets_listen(EerString *host, i32 port);
i32 eer_Sockets_port(i32 s);
i32 eer_Sockets_accept(i32 listener);
i32 eer_Sockets_read(i32 s, void *bytes, i32 from, i32 count);
i32 eer_Sockets_write(i32 s, void *bytes, i32 from, i32 count);
bool eer_Sockets_isLater(i32 error);
void eer_Sockets_finish(i32 s);
void eer_Sockets_close(i32 s);
i32 eer_Sockets_poller(void);
i32 eer_Sockets_bell(void);
void eer_Sockets_ring(i32 bell);
i32 eer_Sockets_watch(i32 poller, i32 s, bool is_new, bool once, bool to_write);
i32 eer_Sockets_wait(i32 poller, i32 millis);

i32 eer_char_type(u32 c);
i32 eer_char_flags(u32 c);
u32 eer_char_upper(u32 c);
u32 eer_char_lower(u32 c);
u32 eer_char_title(u32 c);
i32 eer_char_number(u32 c);

EerString *eer_Text_ofLong(i64 v);
EerString *eer_Text_ofULong(u64 v);
EerString *eer_Text_ofDouble(f64 v);
EerString *eer_Text_ofFloat(f32 v);
EerString *eer_Text_ofChar(u32 c);
EerString *eer_Text_inBase(u64 v, i32 base);
EerString *eer_Text_ofHexDouble(f64 v);
f64n eer_Text_parseDouble(const EerString *s);
f32n eer_Text_parseFloat(const EerString *s);

i32 eer_Formatter_find(const EerString *format, i32 at);
i32 eer_Formatter_check(const EerString *format, void *spec);
i32 eer_Formatter_parse(const EerString *format, i32 at, void *spec);
i32 eer_Formatter_writeLong(void *to, i32 at, const void *spec, i64 v, i32 bits);
i32 eer_Formatter_writeDigits(void *to, i32 at, const void *spec, bool negative, const EerString *digits);
i32 eer_Formatter_writeDouble(void *to, i32 at, const void *spec, f64 v);
i32 eer_Formatter_writeDecimal(void *to, i32 at, const void *spec, bool negative, const EerString *text, i32 point);

/* matrix.c */
void eer_matrix_multiply(void *out, i32 out_at, i32 out_row, const void *a, i32 a_at, i32 a_row, i32 a_column,
                         const void *b, i32 b_at, i32 b_row, i32 n, i32 k, i32 m);
i32 eer_matrix_next_below(const void *numbers, i32 at, i32 end, f64 limit);
void eer_matrix_halve(void *small, void *squares, const void *from, i32 first, i32 rows, i32 at, i32 k, bool in_strips);
void eer_matrix_near(void *distances, const void *a, i32 a_first, const void *small_a, const void *squares_a, const void *b,
                     i32 b_first, const void *small_b, const void *squares_b, i32 n, i32 m, i32 k, const void *limits);
void eer_matrix_distances(void *out, const void *a, i32 a_at, const void *b, i32 b_at, i32 n, i32 m, i32 k,
                          const void *limits);

i32 eer_tree_best_border(void *gains, const void *g, const void *h, i32 first, i32 n, f64 all_g, f64 all_h,
                         f64 lambda, f64 parent, bool is_xgboost, f64 least);

/* bigint.c */
i32 eer_big_compare(const void *a, const void *b);
u64 eer_big_add(void *to, const void *a, const void *b);
void eer_big_subtract(void *to, const void *a, const void *b);
void eer_big_multiply(void *to, const void *a, const void *b, void *space);
void eer_big_multiplyBy(void *to, const void *a, u64 by);
u64 eer_big_divideBy(void *to, const void *a, u64 by);
void eer_big_divide(void *quotient, void *rest, const void *a, const void *b, void *space);
void eer_big_shiftLeft(void *to, const void *a, i32 by);
void eer_big_shiftRight(void *to, const void *a, i32 by);
void eer_big_encode(void *bytes, i32 start, i32 end, void *number, i32 base);
void eer_big_decode(void *to, const EerString *text, i32 from, i32 end, i32 base);
u64 eer_big_multiplyMod(u64 a, u64 b, u64 m);
void eer_big_powMod(void *to, const void *base, const void *exponent, const void *modulus, const void *square, void *space);
void eer_big_reduce(void *first, void *second);

EER_INLINE i32 eer_f32_bits(f32 v) { return ((union { f32 f; i32 i; }) {v}).i; }
EER_INLINE f32 eer_f32_of_bits(i32 v) { return ((union { i32 i; f32 f; }) {v}).f; }
EER_INLINE i64 eer_f64_bits(f64 v) { return ((union { f64 f; i64 i; }) {v}).i; }
EER_INLINE f64 eer_f64_of_bits(i64 v) { return ((union { i64 i; f64 f; }) {v}).f; }

f64 eer_Math_cbrt(f64 x);
f64 eer_Math_expm1(f64 x);
f64 eer_Math_log1p(f64 x);
f64 eer_Math_asin(f64 x);
f64 eer_Math_acos(f64 x);
f64 eer_Math_atan(f64 x);
f64 eer_Math_sinh(f64 x);
f64 eer_Math_cosh(f64 x);
f64 eer_Math_tanh(f64 x);
f64 eer_Math_atan2(f64 y, f64 x);
f64 eer_Math_hypot(f64 x, f64 y);
f64 eer_StrictMath_log(f64 x);
/* Java rounds this one correctly nearly always, which the C library only does with more bits. */
EER_INLINE f64 eer_Math_log10(f64 x) { return (f64) __builtin_log10l(x); }
EER_INLINE i64 eer_Math_multiplyHigh(i64 a, i64 b) { return (i64) (((__int128) a * b) >> 64); }

i64 eer_System_currentTimeMillis(void);
i64 eer_System_nanoTime(void);
i64 eer_wall_nanos(void);
EerString *eer_environment(i32 index);
i64 eer_gc_memory(i32 what);
i32 eer_zone_offset(i64 second);
EerString *eer_System_getenv(EerString *name);
void eer_Array_copy(void *from, i32 at, void *to, i32 to_at, i32 count);

/* The arguments of the program, for `main(String[] args)`. */
void *eer_program_args(const EerType *type, i32 count, char **args);

#include "hardware.h"
#include "threads.h"

/* The compiled program. */
i32 eer_start(i32 count, char **args);

#endif
