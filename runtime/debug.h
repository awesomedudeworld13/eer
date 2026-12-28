/* What programs tell the debugger. They only do so when they are started with `eer debug`. */

#pragma once

/* ----- tables about the program, see src/codegen/debug.rs ----- */

/* What a value consists of. */
typedef struct EerShape {
    enum {
        EER_SHAPE_NOTHING,
        EER_SHAPE_BOOL,
        EER_SHAPE_CHAR,
        EER_SHAPE_SIGNED,
        EER_SHAPE_UNSIGNED,
        EER_SHAPE_FLOAT,
        EER_SHAPE_DOUBLE,
        EER_SHAPE_REFERENCE,
        EER_SHAPE_STRUCT,   /* `count` fields; for an object that holds one: `elem` at the offset `count` */
        EER_SHAPE_FIXED,    /* `count` elements */
        EER_SHAPE_NULLABLE, /* `count` is the offset of the flag */
        EER_SHAPE_POINTER,
        EER_SHAPE_OBJECT,   /* `count` fields, or the elements of an array */
    } kind;
    const char *name;
    u32 size, count;
    const struct EerShape *elem;
    const struct EerField *fields;
} EerShape;

/* `cell` is not 0 if there is only a pointer to a variable on the heap, which has its value there. */
typedef struct EerField {
    const char *name;
    u32 offset, cell;
    const EerShape *shape;
} EerField;

typedef struct EerVariable {
    const char *name;
    u32 first, last; /* the steps at which it exists; the last one is not included */
    u32 cell;
    const EerShape *shape;
} EerVariable;

typedef struct EerGlobal {
    const char *name;
    void *place;
    const EerShape *shape;
} EerGlobal;

typedef struct EerPosition { i32 line, column; } EerPosition;

typedef struct EerCode {
    const char *name, *file;
    const EerPosition *steps;
    u32 step_count;
    const EerVariable *variables;
    u32 variable_count;
    u8 *breaks; /* 1 for steps with a breakpoint */
} EerCode;

/* Where the program lists each of them, so that the debugger finds all. */
#ifdef _WIN32
#define EER_CODE_SECTION ".eer$m"
#else
#define EER_CODE_SECTION "eer_code"
#endif

extern const EerGlobal eer_debug_globals[]; /* in the compiled program */
extern const i32 eer_debug_global_count;

/* ----- the running program ----- */

/* A call of a function. */
typedef struct EerFrame {
    struct EerFrame *caller;
    const EerCode *code;
    void *const *places; /* of its variables */
    u32 step, depth;
} EerFrame;

extern _Thread_local EerFrame *eer_frames;
/* Something may want to stop at the next step, wherever that is. */
extern volatile u8 eer_debug_mode;

void eer_debug_new_thread(void);
void eer_debug_stop(const EerFrame *frame);
/* While one thread has stopped, the others may not end functions that somebody looks at. */
void eer_debug_wait(void);

EER_INLINE void eer_enter(EerFrame *frame) {
    frame->caller = eer_frames;
    frame->depth = eer_frames ? eer_frames->depth + 1 : 1;
    if (EER_UNLIKELY(!eer_frames)) eer_debug_new_thread();
    __atomic_store_n(&eer_frames, frame, __ATOMIC_RELEASE);
}

EER_INLINE void eer_leave(EerFrame *frame) {
    if (EER_UNLIKELY(eer_debug_mode)) eer_debug_wait();
    eer_frames = frame->caller;
}

EER_INLINE void eer_step(EerFrame *frame, u32 step) {
    frame->step = step;
    if (EER_UNLIKELY(frame->code->breaks[step] | eer_debug_mode)) eer_debug_stop(frame);
}
