/* The part of the debugger that is inside of the program. It talks to the editor over a socket.
 *
 * Commands are lines `number name argument ...`, with tabs between them. The answer to each is a line
 * `{"id": number, ...}`. In between come events such as `{"event": "stopped", ...}`. Until the program
 * stops, a thread of its own reads the commands; then the thread that has stopped does what they say. */

#ifdef EER_DEBUG

#include "stack.h"
#include <sys/uio.h>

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

enum { GO, PAUSE, INTO, OVER, OUT };

static struct {
    int socket; /* 0 without a debugger */
    FILE *in;
    pthread_mutex_t lock;
    pthread_cond_t changed;
    DebugThread *threads;
    i32 last_id;
    bool is_stopped;
    i32 action;           /* what to do next: `GO` or how to stop again */
    i32 last_action;      /* the same before the program stopped */
    i32 thread;           /* the one that INTO, OVER and OUT are about */
    u32 depth;            /* where that started */
    const EerCode *code;
    i32 line;
    bool stops_at_throw, stops_uncaught;
    char *command;        /* the next one for the thread that has stopped */
} debug = {.lock = PTHREAD_MUTEX_INITIALIZER, .changed = PTHREAD_COND_INITIALIZER};

static _Thread_local DebugThread *debug_thread;
/* This thread works out something for the debugger, so nothing stops it. */
static _Thread_local bool is_asking;

/* All of the places in the program with code, collected by the linker. */
extern const EerCode *const __start_eer_code[], *const __stop_eer_code[];

/* ----- answers ----- */

typedef struct Message {
    char *text;
    size_t size;
    FILE *out;
} Message;

static void begin_message(Message *a) {
    a->text = NULL;
    a->out = open_memstream(&a->text, &a->size);
    if (!a->out) _exit(1);
}

static void send_message(Message *a) {
    fputc('\n', a->out);
    fclose(a->out);
    for (size_t sent = 0; sent < a->size;) {
        ssize_t n = send(debug.socket, a->text + sent, a->size - sent, MSG_NOSIGNAL);
        if (n < 0 && errno != EINTR) break;
        if (n > 0) sent += (size_t) n;
    }
    free(a->text);
}

static void put_json(FILE *out, const char *text, size_t size) {
    fputc('"', out);
    for (size_t i = 0; i < size; i++) {
        u8 c = (u8) text[i];
        if (c == '"' || c == '\\') fprintf(out, "\\%c", c);
        else if (c < 32) fprintf(out, "\\u%04x", c);
        else fputc(c, out);
    }
    fputc('"', out);
}
static void put_words(FILE *out, const char *text) { put_json(out, text, strlen(text)); }

/* ----- threads ----- */

static pthread_key_t debug_key;

static void forget_thread(void *t) {
    pthread_mutex_lock(&debug.lock);
    for (DebugThread **p = &debug.threads; *p; p = &(*p)->next) {
        if (*p == t) {
            *p = (*p)->next;
            break;
        }
    }
    pthread_mutex_unlock(&debug.lock);
    free(t);
}

void eer_debug_new_thread(void) {
    if (debug_thread) return;
    DebugThread *t = calloc(1, sizeof *t);
    if (!t) return;
    t->frames = &eer_frames;
    pthread_mutex_lock(&debug.lock);
    t->id = ++debug.last_id;
    DebugThread **end = &debug.threads;
    while (*end) end = &(*end)->next;
    *end = t;
    pthread_mutex_unlock(&debug.lock);
    debug_thread = t;
    pthread_setspecific(debug_key, t);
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
        struct iovec to = {bytes, n}, from = {(char *) p + at, n};
        if (process_vm_readv(getpid(), &to, 1, &from, 1, 0) != (ssize_t) n) return false;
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

static void put_string(FILE *out, const EerString *s, bool quoted) {
    /* As much as anybody reads. */
    i32 size = eer_string_size(s), most = 1000;
    bool is_cut = size > most;
    if (is_cut) {
        size = most;
        while (size && (s->data[size] & 0xC0) == 0x80) size--;
    }
    char *text = NULL;
    size_t length = 0;
    FILE *t = open_memstream(&text, &length);
    if (!t) _exit(1);
    if (quoted) fputc('"', t);
    for (i32 i = 0; i < size; i++) {
        u8 c = s->data[i];
        if (quoted && c == '\n') fputs("\\n", t);
        else if (quoted && c == '\t') fputs("\\t", t);
        else if (quoted && (c == '"' || c == '\\')) fprintf(t, "\\%c", c);
        else fputc(c, t);
    }
    if (is_cut) fputs("...", t);
    if (quoted) fputc('"', t);
    fclose(t);
    put_json(out, text, length);
    free(text);
}

static void put_members(FILE *out, i32 view, i32 named, i32 indexed) {
    fprintf(out, ",\"ref\":%d,\"named\":%d,\"indexed\":%d", view, named, indexed);
}

/* Adds the type and the text of a value, and how to ask for its parts. */
static void put_value(FILE *out, const EerShape *shape, void *place) {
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
        fprintf(out, ",\"type\":");
        put_words(out, type);
        fprintf(out, ",\"value\":");
        put_json(out, text, (size_t) n);
        if (is_readable(to, shape->elem->size)) put_members(out, new_view(VALUE, shape, place), 1, 0);
        return;
    }
    case EER_SHAPE_FIXED:
        fprintf(out, ",\"type\":");
        put_words(out, type);
        fprintf(out, ",\"value\":");
        put_words(out, type);
        put_members(out, new_view(VALUE, shape, place), 0, (i32) shape->count);
        return;
    case EER_SHAPE_STRUCT:
        if (shape->elem) {
            put_value(out, shape->elem, (char *) place + shape->count);
            return;
        }
        fprintf(out, ",\"type\":");
        put_words(out, type);
        fprintf(out, ",\"value\":");
        /* Text that can change is a struct with an object that has the characters. */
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
        fprintf(out, ",\"type\":");
        put_words(out, own->name);
        fprintf(out, ",\"value\":");
        if (own == &eer_string_type) {
            put_string(out, object, true);
            return;
        }
        const EerShape *inside = own->shape;
        if (own->elem_size) {
            /* `int[3]` for an `int[]`, and `int[3][]` for an `int[][]` */
            i32 at = (i32) strcspn(own->name, "[");
            char *shown = NULL;
            if (asprintf(&shown, "%.*s[%d]%s", at, own->name, EER_LENGTH(object), own->name + at + 2) < 0) _exit(1);
            put_words(out, shown);
            free(shown);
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
    fprintf(out, ",\"type\":");
    put_words(out, type);
    fprintf(out, ",\"value\":");
    put_json(out, text, (size_t) n);
}

/* ----- parts of values ----- */

/* Goes through what is inside of something. `visit` gets the name and the place of each value. */
typedef struct Visit {
    FILE *out;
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
    fprintf(v->out, "%s{\"name\":", v->count++ ? "," : "");
    put_words(v->out, name);
    put_value(v->out, shape, place);
    fputc('}', v->out);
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
static void set_breaks(FILE *out, char *arguments) {
    char *file = strsep(&arguments, "\t"), *word;
    const EerCode *const *end = __stop_eer_code;
    for (const EerCode *const *c = __start_eer_code; c < end; c++) {
        if (strcmp((*c)->file, file) == 0) memset((*c)->breaks, 0, (*c)->step_count);
    }
    fprintf(out, ",\"lines\":[");
    for (bool first = true; (word = strsep(&arguments, "\t")); first = false) {
        i32 wanted = atoi(word), line = 0;
        for (const EerCode *const *c = __start_eer_code; c < end; c++) {
            if (strcmp((*c)->file, file) != 0) continue;
            for (u32 i = 0; i < (*c)->step_count; i++) {
                i32 at = (*c)->steps[i].line;
                if (at >= wanted && (!line || at < line)) line = at;
            }
        }
        for (const EerCode *const *c = __start_eer_code; line && c < end; c++) {
            if (strcmp((*c)->file, file) != 0) continue;
            /* The head of a `for` loop has several steps; the first one is enough. */
            for (u32 i = 0; i < (*c)->step_count; i++) {
                if ((*c)->steps[i].line == line) {
                    (*c)->breaks[i] = 1;
                    break;
                }
            }
        }
        fprintf(out, "%s%d", first ? "" : ",", line);
    }
    fputc(']', out);
}

static void put_threads(FILE *out) {
    fprintf(out, ",\"threads\":[");
    for (DebugThread *t = debug.threads; t; t = t->next) {
        fprintf(out, "%s{\"id\":%d,\"name\":\"%s %d\"}", t == debug.threads ? "" : ",", t->id, t->id == 1 ? "main" : "Thread", t->id);
    }
    fputc(']', out);
}

/* `stack thread from count` */
static void put_stack(FILE *out, i32 thread, i32 from, i32 count) {
    DebugThread *t = thread_with(thread);
    fprintf(out, ",\"frames\":[");
    i32 total = 0;
    bool first = true;
    for (EerFrame *f = t ? __atomic_load_n(t->frames, __ATOMIC_ACQUIRE) : NULL; f; f = f->caller) {
        if (!f->code->step_count) continue;
        if (total >= from && total - from < count) {
            EerPosition at = f->code->steps[f->step];
            fprintf(out, "%s{\"name\":", first ? "" : ",");
            put_words(out, f->code->name);
            fprintf(out, ",\"file\":");
            put_words(out, f->code->file);
            fprintf(out, ",\"line\":%d,\"column\":%d,\"ref\":%d}", at.line, at.column, new_view(FRAME, NULL, f));
            first = false;
        }
        total++;
    }
    fprintf(out, "],\"total\":%d,\"globals\":%d", total, eer_debug_global_count ? new_view(GLOBALS, NULL, NULL) : 0);
}

static void go_on(void) {
    debug.is_stopped = false;
    eer_debug_mode = debug.action != GO;
    pthread_cond_broadcast(&debug.changed);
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

static void unknown_command(FILE *out) { fprintf(out, ",\"error\":\"this is not possible now\""); }

/* Does what a command says. Those that look at values need a program that has stopped, and are carried
 * out by the thread that has. Returns true for `run`. */
static bool carry_out(char *line, bool can_look) {
    char *rest = line, *id = strsep(&rest, "\t"), *name = strsep(&rest, "\t");
    if (!name) return false;
    if (!rest) rest = "";
    Message a;
    begin_message(&a);
    FILE *out = a.out;
    fprintf(out, "{\"id\":%d", atoi(id));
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
        change_action(name[0] == 'i' ? INTO : name[1] == 'v' ? OVER : OUT, atoi(rest));
    } else if (strcmp(name, "stack") == 0) {
        i32 thread = 0, from = 0, count = 0;
        sscanf(rest, "%d\t%d\t%d", &thread, &from, &count);
        put_stack(out, thread, from, count ? count : INT_MAX);
    } else if (strcmp(name, "values") == 0) {
        i32 view = 0, from = 0, count = 0;
        sscanf(rest, "%d\t%d\t%d", &view, &from, &count);
        fprintf(out, ",\"values\":[");
        Visit v = {.out = out};
        if (view > 0 && view <= view_count) {
            View h = views[view - 1];
            visit_view(&v, &h, from, count > 0 && count < 1000 ? count : 1000);
        }
        fputc(']', out);
    } else if (strcmp(name, "change") == 0) {
        i32 view = atoi(strsep(&rest, "\t"));
        Visit v = {.wanted = rest ? strsep(&rest, "\t") : ""};
        if (view > 0 && view <= view_count && views[view - 1].kind != PARTS) {
            View h = views[view - 1];
            i32 index = v.wanted[0] == '[' ? atoi(v.wanted + 1) : 0;
            visit_view(&v, &h, index, 1);
        }
        if (v.place && rest && change(v.shape, v.place, rest)) put_value(out, v.shape, v.place);
        else fprintf(out, ",\"error\":\"this value cannot be changed to that\"");
    } else {
        unknown_command(out);
    }
    fputc('}', out);
    send_message(&a);
    return runs;
}

static char *read_command(void) {
    char *line = NULL;
    size_t space = 0;
    ssize_t n = getline(&line, &space, debug.in);
    if (n <= 0) _exit(1); /* the debugger has gone */
    if (line[n - 1] == '\n') line[n - 1] = 0;
    return line;
}

static void *read_commands(void *unused) {
    (void) unused;
    for (;;) {
        char *line = read_command();
        pthread_mutex_lock(&debug.lock);
        while (debug.is_stopped && debug.command) pthread_cond_wait(&debug.changed, &debug.lock);
        if (debug.is_stopped) {
            debug.command = line;
            pthread_cond_broadcast(&debug.changed);
        } else {
            carry_out(line, false);
            free(line);
        }
        pthread_mutex_unlock(&debug.lock);
    }
    return NULL;
}

/* ----- stopping ----- */

/* Waits here for what to do next. Other threads wait at their next step. */
static void stay(const char *reason, bool in_any_case, void *exception) {
    fflush(stdout);
    debug.is_stopped = true;
    debug.last_action = debug.action;
    eer_debug_mode = 1;
    Message a;
    begin_message(&a);
    fprintf(a.out, "{\"event\":\"stopped\",\"reason\":\"%s\",\"thread\":%d,\"inAnyCase\":%s", reason, debug_thread->id, in_any_case ? "true" : "false");
    if (exception) {
        fprintf(a.out, ",\"exception\":{\"name\":\"\"");
        put_value(a.out, &object_shape, &exception);
        fputc('}', a.out);
    }
    fputc('}', a.out);
    send_message(&a);
    while (debug.is_stopped) {
        if (!debug.command) {
            pthread_cond_wait(&debug.changed, &debug.lock);
            continue;
        }
        char *line = debug.command;
        carry_out(line, true);
        free(line);
        debug.command = NULL;
        pthread_cond_broadcast(&debug.changed);
    }
    memset(views, 0, (size_t) view_count * sizeof *views);
    view_count = 0;
}

static void wait_for_others(void) {
    while (debug.is_stopped) pthread_cond_wait(&debug.changed, &debug.lock);
}

void eer_debug_wait(void) {
    if (is_asking || !debug.socket) return;
    pthread_mutex_lock(&debug.lock);
    wait_for_others();
    pthread_mutex_unlock(&debug.lock);
}

void eer_debug_stop(const EerFrame *frame) {
    if (is_asking || !debug.socket || !debug_thread) return;
    pthread_mutex_lock(&debug.lock);
    wait_for_others();
    const EerCode *code = frame->code;
    bool is_mine = debug.thread == debug_thread->id;
    bool is_elsewhere = code->steps[frame->step].line != debug.line || code != debug.code;
    const char *reason = NULL;
    if (debug.action == PAUSE) reason = "pause";
    else if (is_mine && debug.action == INTO && (is_elsewhere || frame->depth != debug.depth)) reason = "step";
    else if (is_mine && debug.action == OVER && (frame->depth < debug.depth || (frame->depth == debug.depth && is_elsewhere))) reason = "step";
    else if (is_mine && debug.action == OUT && frame->depth < debug.depth) reason = "step";
    bool in_any_case = reason != NULL;
    if (code->breaks[frame->step]) reason = "breakpoint";
    if (reason) stay(reason, in_any_case, NULL);
    pthread_mutex_unlock(&debug.lock);
}

/* Something is thrown. */
static void debug_throw(void *exception, bool is_caught) {
    if (is_asking || !debug.socket || !debug_thread) return;
    if (!(debug.stops_at_throw || (!is_caught && debug.stops_uncaught)) || !eer_frames) return;
    pthread_mutex_lock(&debug.lock);
    wait_for_others();
    stay("exception", true, exception);
    pthread_mutex_unlock(&debug.lock);
}

static void debug_exit(i32 code) {
    if (!debug.socket) return;
    Message a;
    begin_message(&a);
    fprintf(a.out, "{\"event\":\"exited\",\"code\":%d}", code);
    send_message(&a);
}

/* Waits for the first breakpoints. EER_DEBUGGER is the number of an open socket. */
static void start_debugger(void) {
    const char *number = getenv("EER_DEBUGGER");
    if (!number) return;
    debug.socket = atoi(number);
    unsetenv("EER_DEBUGGER"); /* it is not meant for programs that this one starts */
    fcntl(debug.socket, F_SETFD, FD_CLOEXEC);
    debug.in = fdopen(debug.socket, "r");
    if (!debug.in) _exit(1);
    pthread_key_create(&debug_key, forget_thread);
    eer_gc_add_roots(views, views + MOST_VIEWS);
    Message a;
    begin_message(&a);
    fprintf(a.out, "{\"event\":\"ready\",\"process\":%d}", (int) getpid());
    send_message(&a);
    for (bool runs = false; !runs;) {
        char *line = read_command();
        runs = carry_out(line, false);
        free(line);
    }
    sigset_t all, before;
    sigfillset(&all);
    pthread_sigmask(SIG_SETMASK, &all, &before);
    pthread_t reader;
    if (pthread_create(&reader, NULL, read_commands, NULL)) _exit(1);
    pthread_sigmask(SIG_SETMASK, &before, NULL);
}

#endif
