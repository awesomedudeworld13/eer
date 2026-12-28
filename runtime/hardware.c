/* Memory outside of the collector's reach, and facts about the processor. */

#include "internal.h"
#include <time.h>
#include <unistd.h>

/* ----- class Memory ----- */

void *eer_Memory_allocate(i64 size) {
    void *p = size < 0 ? NULL : calloc(1, size ? (size_t) size : 1);
    if (!p) eer_throw_out_of_memory();
    return p;
}

void *eer_Memory_resize(void *p, i64 size) {
    void *moved = size < 0 ? NULL : realloc(p, size ? (size_t) size : 1);
    if (!moved) eer_throw_out_of_memory();
    return moved;
}

void eer_Memory_free(void *p) { free(p); }

EerString *eer_Memory_text(i8 *chars) { return eer_string_checked((const char *) chars, (i32) strlen((const char *) chars)); }

i8 *eer_Memory_chars(EerString *text) {
    i32 size = eer_string_size(text);
    char *p = malloc((size_t) size + 1);
    if (!p) eer_throw_out_of_memory();
    memcpy(p, text->data, (size_t) size);
    p[size] = 0;
    return (i8 *) p;
}

/* ----- class Cpu ----- */

#ifdef _WIN32
#include "windows.h"

i32 eer_Cpu_pageSize(void) {
    SYSTEM_INFO info;
    GetSystemInfo(&info);
    return (i32) info.dwPageSize;
}
i32 eer_Cpu_count(void) { return (i32) GetActiveProcessorCount(ALL_PROCESSOR_GROUPS); }

/* ----- class System ----- */

/* Windows counts steps of 100 ns since 1601. */
i64 eer_wall_nanos(void) {
    FILETIME t;
    GetSystemTimePreciseAsFileTime(&t);
    return ((i64) ((u64) t.dwHighDateTime << 32 | t.dwLowDateTime) - 116444736000000000) * 100;
}
i64 eer_System_currentTimeMillis(void) { return eer_wall_nanos() / 1000000; }
i64 eer_System_nanoTime(void) { return os_nanos(); }

i32 eer_zone_offset(i64 second) {
    __time64_t moment = second;
    struct tm t;
    return _localtime64_s(&t, &moment) ? 0 : (i32) (_mkgmtime64(&t) - second);
}

/* These stay for as long as the program runs. */
EerString *eer_environment(i32 index) {
    static wchar_t *all;
    if (!all) all = GetEnvironmentStringsW();
    const wchar_t *line = all;
    while (*line == '=') line += wcslen(line) + 1; /* the current folders of other drives */
    for (; index > 0 && *line; index--) line += wcslen(line) + 1;
    if (!*line) return NULL;
    char *text = os_narrow(line);
    EerString *result = eer_string_checked(text, (i32) strlen(text));
    free(text);
    return result;
}

EerString *eer_System_getenv(EerString *name) {
    wchar_t *wide = os_wide((const char *) name->data);
    const wchar_t *value = _wgetenv(wide);
    free(wide);
    if (!value) return NULL;
    char *text = os_narrow(value);
    EerString *result = eer_string_checked(text, (i32) strlen(text));
    free(text);
    return result;
}

#else

i32 eer_Cpu_pageSize(void) { return (i32) sysconf(_SC_PAGESIZE); }
i32 eer_Cpu_count(void) {
    i64 count = sysconf(_SC_NPROCESSORS_ONLN);
    return count > 0 ? (i32) count : 1;
}

/* ----- class System ----- */

i64 eer_System_currentTimeMillis(void) {
    struct timespec t;
    clock_gettime(CLOCK_REALTIME, &t);
    return t.tv_sec * 1000ll + t.tv_nsec / 1000000;
}

extern char **environ;
EerString *eer_environment(i32 index) {
    const char *line = environ[index];
    return line ? eer_string_checked(line, (i32) strlen(line)) : NULL;
}

i64 eer_wall_nanos(void) {
    struct timespec t;
    clock_gettime(CLOCK_REALTIME, &t);
    return t.tv_sec * 1000000000ll + t.tv_nsec;
}

i32 eer_zone_offset(i64 second) {
    time_t moment = second;
    struct tm t;
    return localtime_r(&moment, &t) ? (i32) t.tm_gmtoff : 0;
}

i64 eer_System_nanoTime(void) {
    struct timespec t;
    clock_gettime(CLOCK_MONOTONIC, &t);
    return t.tv_sec * 1000000000ll + t.tv_nsec;
}

EerString *eer_System_getenv(EerString *name) {
    const char *value = getenv((const char *) name->data);
    return value ? eer_string_checked(value, (i32) strlen(value)) : NULL;
}
#endif
