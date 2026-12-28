/* The part of the debugger that is inside of the program. It talks to the editor over a socket.
 *
 * Commands are lines `number name argument ...`, with tabs between them. The answer to each is a line
 * `{"id": number, ...}`. In between come events such as `{"event": "stopped", ...}`. Until the program
 * stops, a thread of its own reads the commands; then the thread that has stopped does what they say. */

#ifdef EER_DEBUG

#include "stack.h"
#include <stdarg.h>
#ifndef _WIN32
#include <sys/uio.h>
#endif

/* These are written in Eer, see the class `Inspector`. */
i32 eer_debug_kind(void *object);
EerString *eer_debug_text(void *object);
void *eer_debug_parts(void *object, i32 from, i32 count);
i32 eer_debug_size(void *object);

_Thread_local EerFrame *eer_frames;
volatile u8 eer_debug_mode;

typedef struct DebugThread {
    struct DebugThread *next;
    i32 id;
    EerFrame **frames;
} DebugThread;

/* ----- what the systems do differently ----- */

#ifdef _WIN32

typedef HANDLE DebugSocket; /* a pipe with two directions */
typedef SRWLOCK DebugLock;
typedef CONDITION_VARIABLE DebugSignal;
#define DEBUG_LOCK SRWLOCK_INIT
#define DEBUG_SIGNAL CONDITION_VARIABLE_INIT
#define lock_debug() AcquireSRWLockExclusive(&debug.lock)
#define unlock_debug() ReleaseSRWLockExclusive(&debug.lock)
#define wait_for_change() SleepConditionVariableSRW(&debug.changed, &debug.lock, INFINITE, 0)
#define tell_change() WakeAllConditionVariable(&debug.changed)

/* Reads or writes some bytes. Returns how many, or -1. One thread writes while another waits for a
 * command, which is only possible with pipes that work in the background. */
static i64 transfer(DebugSocket s, void *bytes, size_t size, bool writes) {
    OVERLAPPED o = {.hEvent = CreateEventW(NULL, TRUE, FALSE, NULL)};
    DWORD n = 0;
    BOOL ok = writes ? WriteFile(s, bytes, (DWORD) size, NULL, &o) : ReadFile(s, bytes, (DWORD) size, NULL, &o);
    if (ok || GetLastError() == ERROR_IO_PENDING) ok = GetOverlappedResult(s, &o, &n, TRUE);
    CloseHandle(o.hEvent);
    return ok ? n : -1;
}

static bool can_copy(void *to, const void *from, size_t size) {
    SIZE_T n;
    return ReadProcessMemory(GetCurrentProcess(), from, to, size, &n) && n == size;
}

static char *strsep(char **rest, const char *ends) {
    char *start = *rest;
    if (!start) return NULL;
    char *end = start + strcspn(start, ends);
    *rest = *end ? end + 1 : NULL;
    *end = 0;
    return start;
}

/* `c:\a\b.eer` is the same as `C:/a/b.eer`. */
static bool is_same_file(const char *a, const char *b) {
    for (;; a++, b++) {
        char x = *a == '\\' ? '/' : *a, y = *b == '\\' ? '/' : *b;
        if (x >= 'A' && x <= 'Z') x += 32;
        if (y >= 'A' && y <= 'Z') y += 32;
        if (x != y) return false;
        if (!x) return true;
    }
}

#else

typedef int DebugSocket;
typedef pthread_mutex_t DebugLock;
typedef pthread_cond_t DebugSignal;
#define DEBUG_LOCK PTHREAD_MUTEX_INITIALIZER
#define DEBUG_SIGNAL PTHREAD_COND_INITIALIZER
#define lock_debug() pthread_mutex_lock(&debug.lock)
#define unlock_debug() pthread_mutex_unlock(&debug.lock)
#define wait_for_change() pthread_cond_wait(&debug.changed, &debug.lock)
#define tell_change() pthread_cond_broadcast(&debug.changed)

/* Reads or writes some bytes. Returns how many, or -1. */
static i64 transfer(DebugSocket s, void *bytes, size_t size, bool writes) {
    ssize_t n;
    do n = writes ? send(s, bytes, size, MSG_NOSIGNAL) : recv(s, bytes, size, 0);
    while (n < 0 && errno == EINTR);
    return n;
}

static bool can_copy(void *to, const void *from, size_t size) {
    struct iovec there = {to, size}, here = {(void *) from, size};
    return process_vm_readv(getpid(), &there, 1, &here, 1, 0) == (ssize_t) size;
}

static bool is_same_file(const char *a, const char *b) { return strcmp(a, b) == 0; }

#endif

/* ----- state ----- */

enum { GO, PAUSE, STEP_INTO, STEP_OVER, STEP_OUT };

static struct {
    DebugSocket socket; /* 0 without a debugger */
    DebugLock lock;
    DebugSignal changed;
    DebugThread *threads;
    i32 last_id;
    bool is_stopped;
    i32 action;           /* what to do next: `GO` or how to stop again */
    i32 last_action;      /* the same before the program stopped */
    i32 thread;           /* the one that STEP_INTO, STEP_OVER and STEP_OUT are about */
    u32 depth;            /* where that started */
    const EerCode *code;
    i32 line;
    bool stops_at_throw, stops_uncaught;
    char *command;        /* the next one for the thread that has stopped */
} debug = {.lock = DEBUG_LOCK, .changed = DEBUG_SIGNAL};

static _Thread_local DebugThread *debug_thread;
/* This thread works out something for the debugger, so nothing stops it. */
static _Thread_local bool is_asking;

/* All of the places in the program with code, collected by the linker. There can be gaps between them. */
#ifdef _WIN32
/* The linker sorts the parts of a section by what comes after the `$`. */
static const EerCode *const first_code __attribute__((used, section(".eer$a")));
static const EerCode *const last_code __attribute__((used, section(".eer$z")));
#define FIRST_CODE (&first_code)
#define LAST_CODE (&last_code)
#else
extern const EerCode *const __start_eer_code[], *const __stop_eer_code[];
#define FIRST_CODE __start_eer_code
#define LAST_CODE __stop_eer_code
#endif
/* `c` becomes each one of a file. */
#define FOR_CODE(c, name) for (const EerCode *const *at_##c = FIRST_CODE, *c; at_##c < LAST_CODE; at_##c++) \
    if ((c = __atomic_load_n(at_##c, __ATOMIC_RELAXED)) && is_same_file(c->file, name))

/* ----- answers ----- */

/* Text that grows. */
typedef struct Words {
    char *data;
    size_t size, room;
} Words;

static void put_bytes(Words *t, const char *bytes, size_t size) {
    if (t->size + size + 1 > t->room) {
        t->room = (t->size + size + 1) * 2;
        t->data = realloc(t->data, t->room);
        if (!t->data) _exit(1);
    }
    memcpy(t->data + t->size, bytes, size);
    t->data[t->size += size] = 0;
}
static void put_char(Words *t, char c) { put_bytes(t, &c, 1); }

/* Only for short text: names go through `put_words`. */
static __attribute__((format(printf, 2, 3))) void add_words(Words *t, const char *format, ...) {
    char some[400];
    va_list list;
    va_start(list, format);
    int n = vsnprintf(some, sizeof some, format, list);
    va_end(list);
    put_bytes(t, some, n < (int) sizeof some ? (size_t) n : sizeof some - 1);
}

/* Sends a line and forgets it. */
static void send_message(Words *t) {
    put_char(t, '\n');
    for (size_t sent = 0; sent < t->size;) {
        i64 n = transfer(debug.socket, t->data + sent, t->size - sent, true);
        if (n <= 0) break;
        sent += (size_t) n;
    }
    free(t->data);
}

static void put_json(Words *out, const char *text, size_t size) {
    put_char(out, '"');
    for (size_t i = 0; i < size; i++) {
        u8 c = (u8) text[i];
        if (c == '"' || c == '\\') add_words(out, "\\%c", c);
        else if (c < 32) add_words(out, "\\u%04x", c);
        else put_char(out, c);
    }
    put_char(out, '"');
}
static void put_words(Words *out, const char *text) { put_json(out, text, strlen(text)); }

/* ----- threads ----- */

#ifdef _WIN32
static DWORD debug_key;
#else
static pthread_key_t debug_key;
#endif

/* The system calls this at the end of a thread. */
static void forget_thread(void *t) {
    lock_debug();
    for (DebugThread **p = &debug.threads; *p; p = &(*p)->next) {
        if (*p == t) {
            *p = (*p)->next;
            break;
        }
    }
    unlock_debug();
    free(t);
}

void eer_debug_new_thread(void) {
    if (debug_thread) return;
    DebugThread *t = calloc(1, sizeof *t);
    if (!t) return;
    t->frames = &eer_frames;
    lock_debug();
    t->id = ++debug.last_id;
    DebugThread **end = &debug.threads;
    while (*end) end = &(*end)->next;
    *end = t;
    unlock_debug();
    debug_thread = t;
#ifdef _WIN32
    FlsSetValue(debug_key, t);
#else
    pthread_setspecific(debug_key, t);
#endif
}

static DebugThread *thread_with(i32 id) {
    DebugThread *t = debug.threads;
    while (t && t->id != id) t = t->next;
    return t;
}

/* ----- values ----- */

/* What the editor can ask for more about, by numbers from 1. They mean nothing after the program has
 * gone on. The collector looks here, too, because some objects are only made for the debugger. */
typedef struct View {
    enum { FRAME, GLOBALS, VALUE, PARTS } kind;
    const EerShape *shape; /* of the value */
    void *place;           /* where it is; for PARTS: the object */
} View;
#define MOST_VIEWS 20000
static View views[MOST_VIEWS];
static i32 view_count;

static i32 new_view(i32 kind, const EerShape *shape, const void *place) {
    if (view_count == MOST_VIEWS) return 0;
    views[view_count] = (View) {kind, shape, (void *) place};
    return ++view_count;
}

/* Reads memory that a pointer of the program leads to, which can be anywhere. */
static bool is_readable(const void *p, size_t size) {
    char bytes[256];
    if (!p) return false;
    for (size_t at = 0; at < size; at += sizeof bytes) {
        size_t n = size - at < sizeof bytes ? size - at : sizeof bytes;
        if (!can_copy(bytes, (const char *) p + at, n)) return false;
    }
    return true;
}

/* Calls something that the program wrote, such as `toString`, and that can throw something. */
typedef struct Question {
    i32 kind, size;
    EerString *text;
    void *parts;
} Question;

static __attribute__((noinline)) void ask_object(void *object, Question *q, i32 from, i32 count) {
    bool was_asking = is_asking;
    is_asking = true;
    EerTry t;
    eer_begin_try(&t);
    if (!eer_save_registers(t.registers)) {
        q->kind = eer_debug_kind(object);
        q->size = eer_debug_size(object);
        if (count) q->parts = eer_debug_parts(object, from, count);
        else q->text = eer_debug_text(object);
        eer_end_try(&t);
    }
    is_asking = was_asking;
}

/* The class `Inspector` tells these kinds of objects apart. */
enum { ORDINARY, PLAIN, LIST, MAP };

static void put_string(Words *out, const EerString *s, bool quoted) {
    /* As much as anybody reads. */
    i32 size = eer_string_size(s), most = 1000;
    bool is_cut = size > most;
    if (is_cut) {
        size = most;
        while (size && (s->data[size] & 0xC0) == 0x80) size--;
    }
    Words made = {0}, *t = &made;
    if (quoted) put_char(t, '"');
    for (i32 i = 0; i < size; i++) {
        u8 c = s->data[i];
        if (quoted && c == '\n') add_words(t, "\\n");
        else if (quoted && c == '\t') add_words(t, "\\t");
        else if (quoted && (c == '"' || c == '\\')) add_words(t, "\\%c", c);
        else put_char(t, c);
    }
    if (is_cut) add_words(t, "...");
    if (quoted) put_char(t, '"');
    put_json(out, made.data ? made.data : "", made.size);
    free(made.data);
}

static void put_members(Words *out, i32 view, i32 named, i32 indexed) {
    add_words(out, ",\"ref\":%d,\"named\":%d,\"indexed\":%d", view, named, indexed);
}

/* Adds the type and the text of a value, and how to ask for its parts. */
static void put_value(Words *out, const EerShape *shape, void *place) {
    const char *type = shape->name;
    char text[64];
    i32 n = -1;
    switch (shape->kind) {
    case EER_SHAPE_NOTHING: n = snprintf(text, sizeof text, "?"); break;
    case EER_SHAPE_BOOL: n = snprintf(text, sizeof text, *(bool *) place ? "true" : "false"); break;
    case EER_SHAPE_CHAR: {
        u32 c = *(u32 *) place;
        if (c < 32 || c == 127) n = snprintf(text, sizeof text, c == '\n' ? "'\\n'" : c == '\t' ? "'\\t'" : "'\\u%04x'", c);
        else {
            text[0] = '\'';
            n = 1 + eer_utf8_encode(text + 1, c);
            text[n++] = '\'';
        }
        break;
    }
    case EER_SHAPE_SIGNED:
        n = eer_format_i64(text, shape->size == 1 ? *(i8 *) place : shape->size == 2 ? *(i16 *) place
            : shape->size == 4 ? *(i32 *) place : *(i64 *) place);
        break;
    case EER_SHAPE_UNSIGNED:
        n = eer_format_u64(text, shape->size == 1 ? *(u8 *) place : shape->size == 2 ? *(u16 *) place
            : shape->size == 4 ? *(u32 *) place : *(u64 *) place);
        break;
    case EER_SHAPE_FLOAT: n = eer_format_f32(text, *(f32 *) place); break;
    case EER_SHAPE_DOUBLE: n = eer_format_f64(text, *(f64 *) place); break;
    case EER_SHAPE_NULLABLE:
        if (*((bool *) place + shape->count)) {
            put_value(out, shape->elem, place);
            return;
        }
        n = snprintf(text, sizeof text, "null");
        break;
    case EER_SHAPE_POINTER: {
        void *to = *(void **) place;
        n = snprintf(text, sizeof text, "%p", to);
        add_words(out, ",\"type\":");
        put_words(out, type);
        add_words(out, ",\"value\":");
        put_json(out, text, (size_t) n);
        if (is_readable(to, shape->elem->size)) put_members(out, new_view(VALUE, shape, place), 1, 0);
        return;
    }
    case EER_SHAPE_FIXED:
        add_words(out, ",\"type\":");
        put_words(out, type);
        add_words(out, ",\"value\":");
        put_words(out, type);
        put_members(out, new_view(VALUE, shape, place), 0, (i32) shape->count);
        return;
    case EER_SHAPE_STRUCT:
        if (shape->elem) {
            put_value(out, shape->elem, (char *) place + shape->count);
            return;
        }
        add_words(out, ",\"type\":");
        put_words(out, type);
        add_words(out, ",\"value\":");
        /* Words that can change is a struct with an object that has the characters. */
        if (strcmp(type, "string") == 0) {
            void *object = *(void **) place;
            Question q = {0};
            if (object) ask_object(object, &q, 0, 0);
            if (q.text) put_string(out, q.text, true);
            else put_words(out, "\"\"");
            return;
        }
        put_words(out, type);
        put_members(out, new_view(VALUE, shape, place), (i32) shape->count, 0);
        return;
    default: {
        void *object = shape->kind == EER_SHAPE_OBJECT ? place : *(void **) place;
        if (!object) {
            n = snprintf(text, sizeof text, "null");
            break;
        }
        const EerType *own = EER_TYPE(object);
        add_words(out, ",\"type\":");
        put_words(out, own->name);
        add_words(out, ",\"value\":");
        if (own == &eer_string_type) {
            put_string(out, object, true);
            return;
        }
        const EerShape *inside = own->shape;
        if (own->elem_size) {
            /* `int[3]` for an `int[]`, and `int[3][]` for an `int[][]` */
            i32 at = (i32) strcspn(own->name, "[");
            Words shown = {0};
            put_bytes(&shown, own->name, (size_t) at);
            add_words(&shown, "[%d]", EER_LENGTH(object));
            put_bytes(&shown, own->name + at + 2, strlen(own->name + at + 2));
            put_words(out, shown.data);
            free(shown.data);
            put_members(out, new_view(VALUE, inside, object), 0, EER_LENGTH(object));
            return;
        }
        Question q = {0};
        ask_object(object, &q, 0, 0);
        if (q.text) put_string(out, q.text, false);
        else put_words(out, own->name);
        if (q.kind == PLAIN || !inside) return;
        if (inside->kind == EER_SHAPE_STRUCT) {
            put_members(out, new_view(VALUE, inside->elem, (char *) object + inside->count), 1, 0);
        } else if (q.kind == ORDINARY) {
            if (inside->count) put_members(out, new_view(VALUE, inside, object), (i32) inside->count, 0);
        } else if (q.size) {
            put_members(out, new_view(PARTS, inside, object), 0, q.size);
        }
        return;
    }
    }
    add_words(out, ",\"type\":");
    put_words(out, type);
    add_words(out, ",\"value\":");
    put_json(out, text, (size_t) n);
}

/* ----- parts of values ----- */

/* Goes through what is inside of something. `visit` gets the name and the place of each value. */
typedef struct Visit {
    Words *out;
    i32 count;
    const char *wanted; /* only this one, to change it */
    const EerShape *shape;
    void *place;
} Visit;

static void visit(Visit *v, const char *name, const EerShape *shape, void *place) {
    if (v->wanted) {
        if (strcmp(name, v->wanted) == 0) {
            v->shape = shape;
            v->place = place;
        }
        return;
    }
    add_words(v->out, "%s{\"name\":", v->count++ ? "," : "");
    put_words(v->out, name);
    put_value(v->out, shape, place);
    put_char(v->out, '}');
}

/* Where a variable is that lambdas may share. */
static void *shared_place(void *place, u32 cell) {
    if (!cell) return place;
    char *object = *(char **) place;
    return object ? object + cell : NULL;
}

static void visit_frame(Visit *v, const EerFrame *frame) {
    const EerCode *code = frame->code;
    for (u32 i = 0; i < code->variable_count; i++) {
        const EerVariable *var = &code->variables[i];
        void *place = shared_place(frame->places[i], var->cell);
        if (!place || frame->step < var->first || frame->step >= var->last) continue;
        /* `this` in a method of a struct is a pointer that nobody wrote. */
        const EerShape *shape = var->shape;
        if (shape->kind == EER_SHAPE_POINTER && strcmp(var->name, "this") == 0) {
            shape = shape->elem;
            place = *(void **) place;
        }
        visit(v, var->name, shape, place);
    }
}

static void visit_elements(Visit *v, const EerShape *elem, char *first, i32 length, i32 from, i32 count) {
    for (i32 i = from; i < length && i - from < count; i++) {
        char name[16];
        snprintf(name, sizeof name, "[%d]", i);
        visit(v, name, elem, first + (size_t) i * elem->size);
    }
}

static const EerShape object_shape = {EER_SHAPE_REFERENCE, "Object", sizeof(void *), 0, NULL, NULL};

static void visit_parts(Visit *v, void *object, i32 from, i32 count) {
    Question q = {0};
    ask_object(object, &q, from, count);
    if (!q.parts) return;
    void **parts = EER_DATA(q.parts);
    i32 n = EER_LENGTH(q.parts);
    if (q.kind == LIST) {
        for (i32 i = 0; i < n; i++) {
            char name[16];
            snprintf(name, sizeof name, "[%d]", from + i);
            visit(v, name, &object_shape, &parts[i]);
        }
        return;
    }
    for (i32 i = 0; i + 1 < n; i += 2) {
        Question key = {0};
        bool is_text = parts[i] && EER_TYPE(parts[i]) == &eer_string_type;
        if (parts[i] && !is_text) ask_object(parts[i], &key, 0, 0);
        const EerString *text = is_text ? parts[i] : key.text;
        char name[200];
        snprintf(name, sizeof name, text ? "%.150s" : "null", text ? (const char *) text->data : "");
        visit(v, name, &object_shape, &parts[i + 1]);
    }
}

static void visit_view(Visit *v, const View *h, i32 from, i32 count) {
    const EerShape *shape = h->shape;
    char *place = h->place;
    switch (h->kind) {
    case FRAME: visit_frame(v, h->place); return;
    case GLOBALS:
        for (i32 i = 0; i < eer_debug_global_count; i++) {
            visit(v, eer_debug_globals[i].name, eer_debug_globals[i].shape, eer_debug_globals[i].place);
        }
        return;
    case PARTS: visit_parts(v, h->place, from, count); return;
    case VALUE: break;
    }
    if (shape->kind == EER_SHAPE_POINTER) {
        visit(v, "*", shape->elem, *(void **) place);
    } else if (shape->kind == EER_SHAPE_FIXED) {
        visit_elements(v, shape->elem, place, (i32) shape->count, from, count);
    } else if (shape->kind == EER_SHAPE_OBJECT && shape->elem) {
        visit_elements(v, shape->elem, EER_DATA(place), EER_LENGTH(place), from, count);
    } else {
        for (u32 i = 0; i < shape->count; i++) {
            const EerField *f = &shape->fields[i];
            void *at = shared_place(place + f->offset, f->cell);
            if (at) visit(v, f->name, f->shape, at);
        }
    }
}

/* Changes a number, a character or a `boolean`. */
static bool change(const EerShape *shape, void *place, const char *text) {
    if (shape->kind == EER_SHAPE_NULLABLE) {
        bool is_null = strcmp(text, "null") == 0;
        if (!is_null && !change(shape->elem, place, text)) return false;
        *((bool *) place + shape->count) = !is_null;
        return true;
    }
    char *end;
    errno = 0;
    switch (shape->kind) {
    case EER_SHAPE_BOOL:
        if (strcmp(text, "true") != 0 && strcmp(text, "false") != 0) return false;
        *(bool *) place = text[0] == 't';
        return true;
    case EER_SHAPE_CHAR: {
        size_t n = strlen(text);
        if (n < 3 || text[0] != '\'' || text[n - 1] != '\'') return false;
        EerString *s = eer_string_checked(text + 1, (i32) n - 2);
        if (eer_string_length(s) != 1) return false;
        *(u32 *) place = eer_String_charAt(s, 0);
        return true;
    }
    case EER_SHAPE_SIGNED: {
        i64 v = strtoll(text, &end, 10);
        i32 bits = (i32) shape->size * 8;
        if (end == text || *end || errno || (bits < 64 && (v >= (i64) 1 << (bits - 1) || v < -((i64) 1 << (bits - 1))))) return false;
        memcpy(place, &v, shape->size); /* all supported processors are little-endian */
        return true;
    }
    case EER_SHAPE_UNSIGNED: {
        u64 v = strtoull(text, &end, 10);
        if (end == text || *end || errno || text[0] == '-' || (shape->size < 8 && v >> shape->size * 8)) return false;
        memcpy(place, &v, shape->size);
        return true;
    }
    case EER_SHAPE_FLOAT:
    case EER_SHAPE_DOUBLE: {
        f64 v = strtod(text, &end);
        if (end == text || *end) return false;
        if (shape->kind == EER_SHAPE_FLOAT) *(f32 *) place = (f32) v;
        else *(f64 *) place = v;
        return true;
    }
    default: return false;
    }
}

/* ----- commands ----- */

/* `break file line ...`: these are the breakpoints in this file from now on. Lines without code move
 * down to the next one that has some. */
static void set_breaks(Words *out, char *arguments) {
    char *file = strsep(&arguments, "\t"), *word;
    FOR_CODE(c, file) memset(c->breaks, 0, c->step_count);
    add_words(out, ",\"lines\":[");
    for (bool first = true; (word = strsep(&arguments, "\t")); first = false) {
        i32 wanted = atoi(word), line = 0;
        FOR_CODE(c, file) {
            for (u32 i = 0; i < c->step_count; i++) {
                i32 at = c->steps[i].line;
                if (at >= wanted && (!line || at < line)) line = at;
            }
        }
        if (line) FOR_CODE(c, file) {
            /* The head of a `for` loop has several steps; the first one is enough. */
            for (u32 i = 0; i < c->step_count; i++) {
                if (c->steps[i].line == line) {
                    c->breaks[i] = 1;
                    break;
                }
            }
        }
        add_words(out, "%s%d", first ? "" : ",", line);
    }
    put_char(out, ']');
}

static void put_threads(Words *out) {
    add_words(out, ",\"threads\":[");
    for (DebugThread *t = debug.threads; t; t = t->next) {
        add_words(out, "%s{\"id\":%d,\"name\":\"%s %d\"}", t == debug.threads ? "" : ",", t->id, t->id == 1 ? "main" : "Thread", t->id);
    }
    put_char(out, ']');
}

/* `stack thread from count` */
static void put_stack(Words *out, i32 thread, i32 from, i32 count) {
    DebugThread *t = thread_with(thread);
    add_words(out, ",\"frames\":[");
    i32 total = 0;
    bool first = true;
    for (EerFrame *f = t ? __atomic_load_n(t->frames, __ATOMIC_ACQUIRE) : NULL; f; f = f->caller) {
        if (!f->code->step_count) continue;
        if (total >= from && total - from < count) {
            EerPosition at = f->code->steps[f->step];
            add_words(out, "%s{\"name\":", first ? "" : ",");
            put_words(out, f->code->name);
            add_words(out, ",\"file\":");
            put_words(out, f->code->file);
            add_words(out, ",\"line\":%d,\"column\":%d,\"ref\":%d}", at.line, at.column, new_view(FRAME, NULL, f));
            first = false;
        }
        total++;
    }
    add_words(out, "],\"total\":%d,\"globals\":%d", total, eer_debug_global_count ? new_view(GLOBALS, NULL, NULL) : 0);
}

static void go_on(void) {
    debug.is_stopped = false;
    eer_debug_mode = debug.action != GO;
    tell_change();
}

static void change_action(i32 action, i32 thread) {
    debug.action = action;
    debug.thread = thread;
    DebugThread *t = thread_with(thread);
    EerFrame *f = t ? *t->frames : NULL;
    debug.depth = f ? f->depth : 0;
    debug.code = f ? f->code : NULL;
    debug.line = f && f->code->step_count ? f->code->steps[f->step].line : 0;
    go_on();
}

static void unknown_command(Words *out) { add_words(out, ",\"error\":\"this is not possible now\""); }

/* Does what a command says. Those that look at values need a program that has stopped, and are carried
 * out by the thread that has. Returns true for `run`. */
static bool carry_out(char *line, bool can_look) {
    char *rest = line, *id = strsep(&rest, "\t"), *name = strsep(&rest, "\t");
    if (!name) return false;
    if (!rest) rest = "";
    Words a = {0};
    Words *out = &a;
    add_words(out, "{\"id\":%d", atoi(id));
    bool runs = false;
    if (strcmp(name, "break") == 0) {
        set_breaks(out, rest);
    } else if (strcmp(name, "throws") == 0) {
        debug.stops_at_throw = strstr(rest, "all") != NULL;
        debug.stops_uncaught = strstr(rest, "uncaught") != NULL;
    } else if (strcmp(name, "run") == 0) {
        runs = true;
    } else if (strcmp(name, "threads") == 0) {
        put_threads(out);
    } else if (strcmp(name, "pause") == 0) {
        if (!debug.is_stopped) {
            debug.action = PAUSE;
            eer_debug_mode = 1;
        }
    } else if (!can_look) {
        unknown_command(out);
    } else if (strcmp(name, "go") == 0) {
        change_action(GO, 0);
    } else if (strcmp(name, "resume") == 0) {
        /* As if it had not stopped, because the condition of a breakpoint does not hold. */
        debug.action = debug.last_action == PAUSE ? GO : debug.last_action;
        go_on();
    } else if (strcmp(name, "into") == 0 || strcmp(name, "over") == 0 || strcmp(name, "out") == 0) {
        change_action(name[0] == 'i' ? STEP_INTO : name[1] == 'v' ? STEP_OVER : STEP_OUT, atoi(rest));
    } else if (strcmp(name, "stack") == 0) {
        i32 thread = 0, from = 0, count = 0;
        sscanf(rest, "%d\t%d\t%d", &thread, &from, &count);
        put_stack(out, thread, from, count ? count : INT_MAX);
    } else if (strcmp(name, "values") == 0) {
        i32 view = 0, from = 0, count = 0;
        sscanf(rest, "%d\t%d\t%d", &view, &from, &count);
        add_words(out, ",\"values\":[");
        Visit v = {.out = out};
        if (view > 0 && view <= view_count) {
            View h = views[view - 1];
            visit_view(&v, &h, from, count > 0 && count < 1000 ? count : 1000);
        }
        put_char(out, ']');
    } else if (strcmp(name, "change") == 0) {
        i32 view = atoi(strsep(&rest, "\t"));
        Visit v = {.wanted = rest ? strsep(&rest, "\t") : ""};
        if (view > 0 && view <= view_count && views[view - 1].kind != PARTS) {
            View h = views[view - 1];
            i32 index = v.wanted[0] == '[' ? atoi(v.wanted + 1) : 0;
            visit_view(&v, &h, index, 1);
        }
        if (v.place && rest && change(v.shape, v.place, rest)) put_value(out, v.shape, v.place);
        else add_words(out, ",\"error\":\"this value cannot be changed to that\"");
    } else {
        unknown_command(out);
    }
    put_char(out, '}');
    send_message(&a);
    return runs;
}

/* Returns the next line, for `free`. Only one thread at a time does this. */
static char *read_command(void) {
    static Words come; /* and not read yet */
    for (size_t searched = 0;;) {
        char *end = come.size > searched ? memchr(come.data + searched, '\n', come.size - searched) : NULL;
        if (end) {
            Words line = {0};
            put_bytes(&line, come.data, (size_t) (end - come.data));
            come.size -= (size_t) (end + 1 - come.data);
            memmove(come.data, end + 1, come.size);
            return line.data;
        }
        searched = come.size;
        char part[4096];
        i64 n = transfer(debug.socket, part, sizeof part, false);
        if (n <= 0) _exit(1); /* the debugger has gone */
        put_bytes(&come, part, (size_t) n);
    }
}

#ifdef _WIN32
static DWORD WINAPI read_commands(void *unused) {
#else
static void *read_commands(void *unused) {
#endif
    (void) unused;
    for (;;) {
        char *line = read_command();
        lock_debug();
        while (debug.is_stopped && debug.command) wait_for_change();
        if (debug.is_stopped) {
            debug.command = line;
            tell_change();
        } else {
            carry_out(line, false);
            free(line);
        }
        unlock_debug();
    }
    return 0;
}

/* ----- stopping ----- */

/* Waits here for what to do next. Other threads wait at their next step. */
static void stay(const char *reason, bool in_any_case, void *exception) {
    fflush(stdout);
    debug.is_stopped = true;
    debug.last_action = debug.action;
    eer_debug_mode = 1;
    Words a = {0};
    add_words(&a, "{\"event\":\"stopped\",\"reason\":\"%s\",\"thread\":%d,\"inAnyCase\":%s", reason, debug_thread->id, in_any_case ? "true" : "false");
    if (exception) {
        add_words(&a, ",\"exception\":{\"name\":\"\"");
        put_value(&a, &object_shape, &exception);
        put_char(&a, '}');
    }
    put_char(&a, '}');
    send_message(&a);
    while (debug.is_stopped) {
        if (!debug.command) {
            wait_for_change();
            continue;
        }
        char *line = debug.command;
        carry_out(line, true);
        free(line);
        debug.command = NULL;
        tell_change();
    }
    memset(views, 0, (size_t) view_count * sizeof *views);
    view_count = 0;
}

static void wait_for_others(void) {
    while (debug.is_stopped) wait_for_change();
}

void eer_debug_wait(void) {
    if (is_asking || !debug.socket) return;
    lock_debug();
    wait_for_others();
    unlock_debug();
}

void eer_debug_stop(const EerFrame *frame) {
    if (is_asking || !debug.socket || !debug_thread) return;
    lock_debug();
    wait_for_others();
    const EerCode *code = frame->code;
    bool is_mine = debug.thread == debug_thread->id;
    bool is_elsewhere = code->steps[frame->step].line != debug.line || code != debug.code;
    const char *reason = NULL;
    if (debug.action == PAUSE) reason = "pause";
    else if (is_mine && debug.action == STEP_INTO && (is_elsewhere || frame->depth != debug.depth)) reason = "step";
    else if (is_mine && debug.action == STEP_OVER && (frame->depth < debug.depth || (frame->depth == debug.depth && is_elsewhere))) reason = "step";
    else if (is_mine && debug.action == STEP_OUT && frame->depth < debug.depth) reason = "step";
    bool in_any_case = reason != NULL;
    if (code->breaks[frame->step]) reason = "breakpoint";
    if (reason) stay(reason, in_any_case, NULL);
    unlock_debug();
}

/* Something is thrown. */
static void debug_throw(void *exception, bool is_caught) {
    if (is_asking || !debug.socket || !debug_thread) return;
    if (!(debug.stops_at_throw || (!is_caught && debug.stops_uncaught)) || !eer_frames) return;
    lock_debug();
    wait_for_others();
    stay("exception", true, exception);
    unlock_debug();
}

static void debug_exit(i32 code) {
    if (!debug.socket) return;
    Words a = {0};
    add_words(&a, "{\"event\":\"exited\",\"code\":%d}", code);
    send_message(&a);
}

/* Waits for the first breakpoints. EER_DEBUGGER is the number of an open socket or pipe. It is not meant
 * for programs that this one starts. */
static void start_debugger(void) {
    const char *number = getenv("EER_DEBUGGER");
    if (!number) return;
#ifdef _WIN32
    debug.socket = (HANDLE) (uintptr_t) strtoull(number, NULL, 10);
    _putenv("EER_DEBUGGER=");
    SetHandleInformation(debug.socket, HANDLE_FLAG_INHERIT, 0);
    debug_key = FlsAlloc(forget_thread);
#else
    debug.socket = atoi(number);
    unsetenv("EER_DEBUGGER");
    fcntl(debug.socket, F_SETFD, FD_CLOEXEC);
    pthread_key_create(&debug_key, forget_thread);
#endif
    eer_gc_add_roots(views, views + MOST_VIEWS);
    Words a = {0};
    add_words(&a, "{\"event\":\"ready\",\"process\":%d}", (int) getpid());
    send_message(&a);
    for (bool runs = false; !runs;) {
        char *line = read_command();
        runs = carry_out(line, false);
        free(line);
    }
#ifdef _WIN32
    HANDLE reader = CreateThread(NULL, 0, read_commands, NULL, 0, NULL);
    if (!reader) _exit(1);
    CloseHandle(reader);
#else
    sigset_t all, before;
    sigfillset(&all);
    pthread_sigmask(SIG_SETMASK, &all, &before);
    pthread_t reader;
    if (pthread_create(&reader, NULL, read_commands, NULL)) _exit(1);
    pthread_sigmask(SIG_SETMASK, &before, NULL);
#endif
}

#endif
