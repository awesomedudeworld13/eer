/* What Java's class Character says about characters, and upper and lower case text. */

#include "internal.h"
#include "unicode_data.h"

static const struct CharInfo *char_info(u32 c) {
    if (c > 0x10FFFF) c = 0x10FFFF; /* That is no character, either. */
    u32 middle = 32u * (CHAR_TOP[c >> 9] - 32u) + (c >> 4 & 31);
    return &CHAR_INFO[CHAR_KINDS[16u * CHAR_MIDDLE[middle] + (c & 15)]];
}

i32 eer_char_type(u32 c) { return char_info(c)->type; }
i32 eer_char_flags(u32 c) { return char_info(c)->flags; }
u32 eer_char_upper(u32 c) {
    if (c < 128) return c - (c >= 'a' && c <= 'z' ? 32 : 0);
    return c + (u32) char_info(c)->upper;
}
u32 eer_char_lower(u32 c) {
    if (c < 128) return c + (c >= 'A' && c <= 'Z' ? 32 : 0);
    return c + (u32) char_info(c)->lower;
}
u32 eer_char_title(u32 c) { return c + (u32) char_info(c)->title; }

i32 eer_char_number(u32 c) {
    i32 low = 0, high = sizeof CHAR_NUMBERS / sizeof *CHAR_NUMBERS;
    while (low < high) {
        i32 middle = (low + high) / 2;
        if ((u32) CHAR_NUMBERS[middle].start <= c) low = middle + 1;
        else high = middle;
    }
    i32 add = low ? CHAR_NUMBERS[low - 1].add : -1;
    return c > 0x10FFFF ? -1 : add == -1 || add == -2 ? add : (i32) c + add;
}

/* What a character becomes in upper case text if it is more than one, or NULL. */
static const char *upper_text(u32 c) {
    i32 low = 0, high = sizeof UPPER_TEXT / sizeof *UPPER_TEXT;
    while (low < high) {
        i32 middle = (low + high) / 2;
        u32 found = (u32) UPPER_TEXT[middle].c;
        if (found == c) return UPPER_TEXT[middle].text;
        if (found < c) low = middle + 1;
        else high = middle;
    }
    return NULL;
}

static bool is_cased(u32 c) { return eer_char_flags(c) & (EER_CHAR_LOWER | EER_CHAR_UPPER) || eer_char_type(c) == 3; }

/* Letters, digits and marks, and punctuation inside of a word such as the one in "don't".
 * Chinese and Japanese characters do not go together with letters. */
static bool is_in_word(u32 c) {
    i32 type = eer_char_type(c);
    if (c >= 0x3040 && (c < 0x3100 || eer_char_flags(c) & EER_CHAR_IDEOGRAPHIC)) return false;
    return (type >= 1 && type <= 11) || type == 20 || type == 23 || c == '\'' || c == '.' || c == '"' || c == 0xAD || c == 0x2027;
}

/* A capital sigma has another small letter at the end of a word. */
static bool is_final(const u8 *start, const u8 *at, const u8 *end) {
    bool after_letter = false;
    for (const u8 *p = at; p > start && !after_letter;) {
        do p--;
        while ((*p & 0xC0) == 0x80);
        u32 c = decode(p);
        if (!is_in_word(c)) return false;
        after_letter = is_cased(c);
    }
    for (const u8 *p = at + 2; p < end && after_letter; p += char_size(*p)) {
        u32 c = decode(p);
        if (!is_in_word(c)) break;
        if (is_cased(c)) return false;
    }
    return after_letter;
}

/* Writes text in another case, or only measures it if `out` is NULL. Returns the size. */
static i32 change_case(const EerString *s, bool upper, u8 *out) {
    const u8 *p = s->data, *end = p + eer_string_size(s);
    i32 n = 0;
    while (p < end) {
        char buffer[4];
        const char *text = buffer;
        u32 c = decode(p);
        i32 size;
        if (c >= 128 && upper && (text = upper_text(c))) {
            size = (i32) strlen(text);
        } else if (c == 0x130 && !upper) {
            text = "i\xCC\x87"; /* a small i with an extra dot */
            size = 3;
        } else {
            text = buffer;
            if (c == 0x3A3 && !upper) c = is_final(s->data, p, end) ? 0x3C2 : 0x3C3;
            else c = upper ? eer_char_upper(c) : eer_char_lower(c);
            size = eer_utf8_encode(buffer, c);
        }
        if (out) memcpy(out + n, text, (size_t) size);
        n += size;
        p += char_size(*p);
    }
    return n;
}

static EerString *with_case(const EerString *s, bool upper) {
    i32 size = eer_string_size(s);
    if (is_ascii(s)) {
        i32 i = 0;
        u8 first = upper ? 'a' : 'A';
        while (i < size && (u8) (s->data[i] - first) > 25) i++;
        if (i == size) return (EerString *) s;
        EerString *out = eer_string_alloc(size, size);
        for (i = 0; i < size; i++) out->data[i] = s->data[i] ^ ((u8) (s->data[i] - first) <= 25) << 5;
        return out;
    }
    i32 new_size = change_case(s, upper, NULL);
    EerString *out = eer_string_alloc(new_size, 0);
    change_case(s, upper, out->data);
    if (new_size == size && memcmp(out->data, s->data, (size_t) size) == 0) return (EerString *) s;
    out->lens = EER_LENS(count_chars(out->data, new_size), new_size);
    return out;
}

EerString *eer_String_upper(const EerString *s) { return with_case(s, true); }
EerString *eer_String_lower(const EerString *s) { return with_case(s, false); }

/* Java compares letters in both cases if it ignores the case, because some are only equal in one. */
static u32 fold_case(u32 c) { return eer_char_lower(eer_char_upper(c)); }

/* Like `compareTo`, for the characters of both from some byte on, at most `count` of them. */
i32 eer_String_compareParts(const EerString *a, i32 a_at, const EerString *b, i32 b_at, i32 count, bool fold) {
    const u8 *p = a->data + a_at, *a_end = a->data + eer_string_size(a);
    const u8 *q = b->data + b_at, *b_end = b->data + eer_string_size(b);
    while (count-- > 0) {
        if (p == a_end || q == b_end) return eer_string_length(a) - eer_string_length(b);
        if (*p != *q || *p >= 128) {
            u32 c = decode(p), d = decode(q);
            if (fold && c != d) c = fold_case(c), d = fold_case(d);
            if (c != d) return (i32) c - (i32) d;
        }
        p += char_size(*p);
        q += char_size(*q);
    }
    return 0;
}

/* Where a character starts. */
i32 eer_String_byteOf(const EerString *s, i32 index) { return byte_at(s, index); }
