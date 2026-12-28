/* The parts of the runtime that work differently on Windows: the end of a stack, bad memory accesses,
 * and starting threads. This is a part of stack.c.
 *
 * Windows itself notices when a stack is full. It takes a guard page away, as it does whenever a stack
 * grows, and reports an error to `on_exception`, which may use the last STACK_RESERVE bytes. So does
 * eer_throw_stack_overflow. After the exception was caught, the guard page has to come back. */

#define STACK_RESERVE ((size_t) 256 << 10)
#define STACK_EXTRA (STACK_RESERVE + ((size_t) 64 << 10))
#define STACK_PROBE ((size_t) 64 << 10)

/* Whether the thread uses the reserve. */
static _Thread_local bool is_full;

/* Whether stacks do not grow, because all of their memory is there from the start: so it is in Wine,
 * which runs programs for Windows on Linux. Then the guard page would come too late. */
static bool is_fixed;

static void set_guard(void) {
    DWORD before;
    VirtualProtect(eer_stack_low + STACK_EXTRA, 4096, PAGE_READWRITE | PAGE_GUARD, &before);
}

/* Where the stack became full. */
static _Thread_local CONTEXT full_at;

/* Large variables are made ready by this function of the C compiler. It has stored two registers. */
void ___chkstk_ms(void);

/* Lets the thread continue in eer_throw_stack_overflow. */
static void throw_overflow(CONTEXT *c) {
    full_at = *c;
    if (c->Rip - (uintptr_t) ___chkstk_ms < 64) {
        full_at.Rip = ((uintptr_t *) c->Rsp)[2];
        full_at.Rsp += 24;
    }
    eer_trace_start = &full_at;
    c->Rsp = (c->Rsp & ~(uintptr_t) 15) - 40; /* functions may store their arguments above the return address */
    c->Rip = (uintptr_t) eer_throw_stack_overflow;
    c->EFlags &= ~0x400u; /* functions expect that strings are copied forwards */
}

__attribute__((noinline)) void eer_stack_probe(void) {
    char *here = __builtin_frame_address(0);
    if (!eer_stack_low || is_full || here - eer_stack_low > (ptrdiff_t) (STACK_EXTRA + STACK_PROBE)) return;
    is_full = true;
    eer_throw_stack_overflow();
}

/* Called when an exception was caught, with the stack that is left then. */
static void after_overflow(void) {
    is_full = false;
    if (is_fixed) set_guard();
    else _resetstkoflw();
}

static LONG WINAPI on_exception(EXCEPTION_POINTERS *e) {
    const EXCEPTION_RECORD *what = e->ExceptionRecord;
    CONTEXT *c = e->ContextRecord;
    if (!eer_stack_low) return EXCEPTION_CONTINUE_SEARCH; /* not one of our threads */
    if (what->ExceptionCode == EXCEPTION_STACK_OVERFLOW) {
        if (is_full) {
            print_text("StackOverflowError: the stack is full\n");
            TerminateProcess(GetCurrentProcess(), 1);
        }
        is_full = true;
        throw_overflow(c);
        return EXCEPTION_CONTINUE_EXECUTION;
    }
    if (what->ExceptionCode != EXCEPTION_ACCESS_VIOLATION) return EXCEPTION_CONTINUE_SEARCH;
    static _Atomic bool is_reported;
    if (!atomic_exchange(&is_reported, true)) {
        print_text("the program used memory that it may not use, at address 0x");
        print_number(what->ExceptionInformation[1], 16);
        print_text("\n");
        print_calls(c);
    }
    TerminateProcess(GetCurrentProcess(), EXCEPTION_ACCESS_VIOLATION);
    return EXCEPTION_CONTINUE_SEARCH;
}

static void install_handler(void) { AddVectoredExceptionHandler(1, on_exception); }

static void divide_stack(void) {
    ULONG_PTR low, high;
    ULONG reserve = STACK_RESERVE;
    GetCurrentThreadStackLimits(&low, &high);
    SetThreadStackGuarantee(&reserve);
    eer_stack_low = (char *) low;
    MEMORY_BASIC_INFORMATION there;
    is_fixed = VirtualQuery(eer_stack_low + STACK_EXTRA, &there, sizeof there) && there.State == MEM_COMMIT;
    if (is_fixed) set_guard();
}

static void restore_stack(void) { eer_stack_low = NULL; }
