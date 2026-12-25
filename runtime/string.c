/* Strings. */

#include "internal.h"

EerString *eer_string_alloc(i32 size, i32 length) {
    EerString *s = eer_alloc(sizeof(EerString) + (size_t) size + 1);
    s->lens = EER_LENS(length, size);
    return s;
}

static i32 count_chars(const u8 *s, i32 size) {
    i32 n = 0;
    /* Every byte except the continuation bytes 10xxxxxx starts a character. */
    for (i32 i = 0; i < size; i++) n += (s[i] & 0xC0) != 0x80;
    return n;
}

EerString *eer_string_from(const char *utf8) {
    i32 size = (i32) strlen(utf8);
    EerString *s = eer_string_alloc(size, count_chars((const u8 *) utf8, size));
    memcpy(s->data, utf8, (size_t) size);
    return s;
}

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
