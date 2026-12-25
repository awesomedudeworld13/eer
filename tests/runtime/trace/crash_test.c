/* Programs that end badly. The argument says how; run.sh checks the messages and the exit status. */

#include "check.h"
#include <fcntl.h>
#include <signal.h>
#include <sys/mman.h>
#include <unistd.h>

static volatile int zero;
static volatile int sink;
static bool throw_fails;

static NOINLINE int forever(int n) { return forever(n + 1) + zero; }

EER_NORETURN void eer_throw_stack_overflow(void) {
    if (throw_fails) forever(0);
    write(1, "caught\n", 7);
    _exit(7);
}

#line 10 "crash.eer"
static NOINLINE NOMERGE int load(const volatile int *p) {
    return *p + zero;
}
static NOINLINE int call(int (*f)(int)) {
    return f(1) + zero;
}
static NOINLINE int copy(void *to) {
    static char data[1000];
    __builtin_memcpy(to, data, sizeof data - (size_t) zero);
    return 1 + zero;
}
static NOINLINE int huge_frames(int n) {
    volatile char data[5000000];
    data[n] = 1;
    return huge_frames(n + 1) + data[zero];
}
static NOINLINE void *past_the_end_of_a_file(void) {
    return mmap(NULL, 1 << 20, PROT_READ, MAP_PRIVATE, open("/proc/self/exe", O_RDONLY), 1 << 30);
}
#define CASE(name) else if (strcmp(how, name) == 0)
static NOINLINE void crash(void *how) {
    if (!how) return;
#line 50 "crash.eer"
    CASE("null") sink = load(NULL);
    CASE("wild") sink = load((int *) 0x123456789000);
    CASE("strange") sink = load((int *) 0xDEADBEEFDEADBEEF);
    CASE("code") sink = call((int (*)(int)) 0x123456789000);
    CASE("libc") sink = copy((void *) 0x123456789000);
    CASE("closed") eer_stack_low[(256 << 10) + 100] = 1;
    CASE("file") sink = load(past_the_end_of_a_file());
    CASE("signal") kill(getpid(), SIGSEGV);
    CASE("full") throw_fails = true, forever(0);
    CASE("huge") huge_frames(0);
}

#line 100 "crash_test.c"
int main(int count, char **args) {
    EerThreadHandle thread;
    if (count == 2) return eer_run_on_stack(crash, args[1], 1 << 20);
    /* With another argument, the crash happens on a second thread. */
    eer_run_on_stack(crash, NULL, 1 << 20);
    eer_start_on_stack(&thread, crash, args[1], 1 << 20);
    pthread_join(thread, NULL);
}
