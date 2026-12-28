/* What the rest of the runtime needs from Windows: memory, waiting, threads and names of files.
 * The same functions for Linux are at the start of memory.c. */
#ifndef EER_WINDOWS_H
#define EER_WINDOWS_H

#ifndef _WIN32_WINNT
#define _WIN32_WINNT 0x0A00 /* Windows 10 */
#endif
#define WIN32_LEAN_AND_MEAN
#define NOMINMAX
/* The headers only declare what this version has: Windows 10. */
#undef _WIN32_WINNT
#define _WIN32_WINNT 0x0A00
/* The runtime has other uses for these names. */
#define CHAR_INFO WindowsCharInfo
#define GROUP WindowsGroup
#include <winsock2.h>
#include <windows.h>
#undef CHAR_INFO
#undef GROUP
#undef ALTERNATE
#undef small
#include <timeapi.h>
#include <emmintrin.h>
#include <stdint.h>
#include <stdlib.h>
#include <string.h>
#include "eer_rt.h"
#include <stdatomic.h>

/* ----- memory ----- */

/* Reserves a range of addresses that cannot be used yet. Returns 0 if that would take more than half
 * of the addresses that are left. */
static uintptr_t os_reserve(size_t size) {
    void *p = VirtualAlloc(NULL, 2 * size, MEM_RESERVE, PAGE_NOACCESS);
    if (!p) return 0;
    VirtualFree(p, 0, MEM_RELEASE);
    return (uintptr_t) VirtualAlloc(NULL, size, MEM_RESERVE, PAGE_NOACCESS);
}

/* Makes a part of the range usable. It is zero at first. */
static bool os_commit(void *p, size_t size) { return VirtualAlloc(p, size, MEM_COMMIT, PAGE_READWRITE) != NULL; }

/* Gives memory back. It stays usable, and is zero when it is used again. */
static void os_release(void *p, size_t size) {
    VirtualFree(p, size, MEM_DECOMMIT);
    if (!os_commit(p, size)) abort();
}

static void os_use_huge_pages(void *p, size_t size) { (void) p, (void) size; } /* takes special rights */

static size_t os_memory(void) {
    MEMORYSTATUSEX m = {.dwLength = sizeof m};
    return GlobalMemoryStatusEx(&m) ? (size_t) m.ullTotalPhys : (size_t) 1 << 30;
}

static u32 os_processors(void) {
    DWORD_PTR own, all;
    return GetProcessAffinityMask(GetCurrentProcess(), &own, &all) && own ? (u32) __builtin_popcountll(own) : 1;
}

/* ----- time ----- */

/* Nanoseconds since some moment in the past. */
static i64 os_nanos(void) {
    static _Atomic i64 per_second;
    i64 frequency = atomic_load_explicit(&per_second, memory_order_relaxed);
    LARGE_INTEGER n;
    if (!frequency) {
        QueryPerformanceFrequency(&n);
        atomic_store_explicit(&per_second, frequency = n.QuadPart, memory_order_relaxed);
    }
    QueryPerformanceCounter(&n);
    return n.QuadPart / frequency * 1000000000 + n.QuadPart % frequency * 1000000000 / frequency;
}

static u64 os_now(void) { return (u64) os_nanos(); }

/* ----- waiting ----- */

/* Sleeps until somebody calls `os_wake`, unless *p has changed already. May return early. */
static void os_wait(_Atomic u32 *p, u32 value) { WaitOnAddress((void *) p, &value, sizeof value, INFINITE); }

static void os_wake(_Atomic u32 *p, int threads) {
    if (threads == 1) WakeByAddressSingle((void *) p);
    else WakeByAddressAll((void *) p);
}

/* Waits a little, and longer after many tries. */
static void os_pause(u32 tries) {
    if (tries > 1000) Sleep(tries > 2000);
    else YieldProcessor();
}

/* Like `memmove`. But that one copies some bytes on their own, and another thread could then read half
 * of a reference. This copies 8 bytes at once if the places and the size are multiples of 8. */
static void copy_values(void *target, const void *source, size_t size) {
    char *to = target;
    const char *from = source;
    if (((uintptr_t) to | (uintptr_t) from | size) & 7) {
        memmove(to, from, size);
        return;
    }
    /* The compiler would turn a simple loop into a call of `memmove`. */
#define KEEP_LOOP __asm__ volatile("" ::: "memory")
#define COPY_32(at) do { \
        __m128i a = _mm_loadu_si128((const __m128i *) (from + (at))), b = _mm_loadu_si128((const __m128i *) (from + (at) + 16)); \
        _mm_storeu_si128((__m128i *) (to + (at)), a); \
        _mm_storeu_si128((__m128i *) (to + (at) + 16), b); \
        KEEP_LOOP; \
    } while (0)
#define COPY_8(at) do { \
        *(volatile uint64_t *) (to + (at)) = *(const volatile uint64_t *) (from + (at)); \
    } while (0)
    if ((uintptr_t) to - (uintptr_t) from >= size) { /* also if `to` comes first */
        size_t i = 0;
        for (; i + 32 <= size; i += 32) COPY_32(i);
        for (; i < size; i += 8) COPY_8(i);
    } else {
        size_t i = size;
        for (; i >= 32; i -= 32) COPY_32(i - 32);
        for (; i; i -= 8) COPY_8(i - 8);
    }
#undef COPY_8
#undef COPY_32
#undef KEEP_LOOP
}

/* ----- text ----- */

/* Finds the first place where the bytes `part` are. */
static void *memmem(const void *all, size_t size, const void *part, size_t length) {
    if (!length) return (void *) all;
    if (length > size) return NULL;
    const char *at = all, *last = at + (size - length);
    while ((at = memchr(at, *(const char *) part, (size_t) (last - at) + 1))) {
        if (!memcmp(at, part, length)) return (void *) at;
        if (at++ == last) break;
    }
    return NULL;
}

/* Windows wants UTF-16. The result has to be given to `free`. */
static wchar_t *os_wide(const char *text) {
    int size = MultiByteToWideChar(CP_UTF8, 0, text, -1, NULL, 0);
    wchar_t *wide = calloc((size_t) size + 1, sizeof *wide);
    if (wide) MultiByteToWideChar(CP_UTF8, 0, text, -1, wide, size);
    return wide;
}

static char *os_narrow(const wchar_t *text) {
    int size = WideCharToMultiByte(CP_UTF8, 0, text, -1, NULL, 0, NULL, NULL);
    char *narrow = calloc((size_t) size + 1, 1);
    if (narrow) WideCharToMultiByte(CP_UTF8, 0, text, -1, narrow, size, NULL, NULL);
    return narrow;
}

#endif
