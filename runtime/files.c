/* Files: class Disk of the standard library. Errors are negative error codes. */
#include "internal.h"
#include <dirent.h>
#include <errno.h>
#include <fcntl.h>
#include <sys/stat.h>
#include <unistd.h>

static EerString *text_from_c(const char *text) { return eer_string_checked(text, (i32) strlen(text)); }

#ifdef _WIN32
#include <io.h>
#include <direct.h>

/* Files have names in UTF-16, and lines end as the program wants it. */
#define USE_PATH(result, path, call) __extension__({ \
        wchar_t *p = os_wide((const char *) (path)->data); \
        result r_ = call; \
        free(p); \
        r_; \
    })
#define stat_path(path, out) USE_PATH(int, path, _wstat64(p, out))
#define mkdir(path, mode) USE_PATH(int, path, _wmkdir(p))
#define FileInfo struct _stat64
#define path_text(s) (s)

/* What went wrong, as an error code of C. */
static int last_error(void) {
    switch (GetLastError()) {
    case ERROR_FILE_NOT_FOUND: case ERROR_PATH_NOT_FOUND: case ERROR_BAD_PATHNAME: case ERROR_BAD_NETPATH: return ENOENT;
    case ERROR_FILE_EXISTS: case ERROR_ALREADY_EXISTS: return EEXIST;
    case ERROR_DIR_NOT_EMPTY: return ENOTEMPTY;
    case ERROR_DIRECTORY: return ENOTDIR;
    case ERROR_TOO_MANY_OPEN_FILES: return EMFILE;
    case ERROR_DISK_FULL: return ENOSPC;
    case ERROR_INVALID_NAME: return EINVAL;
    default: return EACCES;
    }
}

static int remove_path(EerString *path) {
    bool done = USE_PATH(bool, path, GetFileAttributesW(p) & FILE_ATTRIBUTE_DIRECTORY
        && GetFileAttributesW(p) != INVALID_FILE_ATTRIBUTES ? RemoveDirectoryW(p) : DeleteFileW(p));
    if (!done) errno = last_error();
    return done ? 0 : -1;
}

/* Like `_wopen`, but a file that is open can be deleted and renamed, as on other systems. */
static int open_file(EerString *path, i32 how) {
    static const DWORD access[] = {GENERIC_READ, GENERIC_WRITE, FILE_APPEND_DATA | SYNCHRONIZE, GENERIC_WRITE};
    static const DWORD start[] = {OPEN_EXISTING, CREATE_ALWAYS, OPEN_ALWAYS, CREATE_NEW};
    HANDLE file = USE_PATH(HANDLE, path, CreateFileW(p, access[how], FILE_SHARE_READ | FILE_SHARE_WRITE | FILE_SHARE_DELETE,
        NULL, start[how], FILE_ATTRIBUTE_NORMAL, NULL));
    if (file == INVALID_HANDLE_VALUE) {
        errno = last_error();
        return -1;
    }
    int number = _open_osfhandle((intptr_t) file, _O_BINARY | _O_NOINHERIT | (how == 0 ? _O_RDONLY : how == 2 ? _O_APPEND : 0));
    if (number < 0) CloseHandle(file);
    return number;
}

/* Unlike `rename`, this replaces a file that has the new name. */
static int rename_path(EerString *from, EerString *to) {
    wchar_t *target = os_wide((const char *) to->data);
    bool done = USE_PATH(bool, from, MoveFileExW(p, target, MOVEFILE_REPLACE_EXISTING));
    if (!done) errno = last_error();
    free(target);
    return done ? 0 : -1;
}

#define DIR _WDIR
#define dirent _wdirent
#define opendir(path) USE_PATH(_WDIR *, path, _wopendir(p))
#define readdir _wreaddir
#define closedir _wclosedir
#define IS_NAME(entry, text) (!wcscmp((entry)->d_name, L##text))
static EerString *entry_name(const struct dirent *e) {
    char *name = os_narrow(e->d_name);
    EerString *text = text_from_c(name ? name : "");
    free(name);
    return text;
}

/* With `/`, which Windows understands as well. */
static char *current_folder(char *text, size_t size) {
    wchar_t *wide = _wgetcwd(NULL, 0);
    char *narrow = wide ? os_narrow(wide) : NULL;
    bool fits = narrow && strlen(narrow) < size;
    if (fits) for (char *c = strcpy(text, narrow); *c; c++) if (*c == '\\') *c = '/';
    free(wide);
    free(narrow);
    return fits ? text : NULL;
}
#else
static const char *path_text(const EerString *s) { return (const char *) s->data; }
#define FileInfo struct stat
#define stat_path stat
#define remove_path(path) remove(path_text(path))
#define rename_path(from, to) rename(path_text(from), path_text(to))
#define IS_NAME(entry, text) (!strcmp((entry)->d_name, text))
#define entry_name(entry) text_from_c((entry)->d_name)
#define current_folder getcwd
#endif

#ifndef _WIN32
static int open_file(EerString *path, i32 how) {
    static const int flags[] = {
        O_RDONLY, O_WRONLY | O_CREAT | O_TRUNC, O_WRONLY | O_CREAT | O_APPEND, O_WRONLY | O_CREAT | O_EXCL
    };
    return open(path_text(path), flags[how] | O_CLOEXEC, 0666);
}
#endif

i32 eer_Disk_open(EerString *path, i32 how) {
    int file = open_file(path, how);
    return file < 0 ? -errno : file;
}

#ifdef _WIN32
#include <ntsecapi.h>

bool eer_Disk_isWindows(void) { return true; }

void eer_Disk_random(void *bytes) {
    if (!RtlGenRandom(EER_DATA(bytes), (ULONG) EER_LENGTH(bytes))) abort();
}

/* What is typed on a console can have any characters only if it is read as UTF-16. */
static i32 read_console(HANDLE console, char *to, i32 count) {
    static char text[4096];
    static i32 at, size;
    static SRWLOCK lock = SRWLOCK_INIT;
    AcquireSRWLockExclusive(&lock);
    if (at == size) {
        wchar_t wide[1024];
        DWORD n = 0;
        at = size = 0;
        bool ok = ReadConsoleW(console, wide, 1023, &n, NULL);
        if (ok && n && IS_HIGH_SURROGATE(wide[n - 1])) {
            DWORD more = 0;
            ok = ReadConsoleW(console, wide + n, 1, &more, NULL);
            n += more;
        }
        /* Ctrl+Z at the start of a line is the end of the input. */
        if (ok && n && wide[0] != 26) size = WideCharToMultiByte(CP_UTF8, 0, wide, (int) n, text, sizeof text, NULL, NULL);
    }
    i32 n = count < size - at ? count : size - at;
    memcpy(to, text + at, (size_t) n);
    at += n;
    ReleaseSRWLockExclusive(&lock);
    return n;
}
#else
#include <sys/random.h>

bool eer_Disk_isWindows(void) { return false; }

void eer_Disk_random(void *bytes) {
    for (i32 at = 0, size = EER_LENGTH(bytes); at < size;) {
        ssize_t n = getrandom((char *) EER_DATA(bytes) + at, (size_t) (size - at), 0);
        if (n > 0) at += (i32) n;
        else if (errno != EINTR) abort();
    }
}
#endif

i32 eer_Disk_read(i32 file, void *bytes, i32 from, i32 count) {
#ifdef _WIN32
    DWORD mode;
    HANDLE console = file == 0 ? GetStdHandle(STD_INPUT_HANDLE) : NULL;
    if (file == 0 && GetConsoleMode(console, &mode)) return read_console(console, (char *) EER_DATA(bytes) + from, count);
#endif
    ssize_t n;
    do n = read(file, (char *) EER_DATA(bytes) + from, (size_t) count);
    while (n < 0 && errno == EINTR);
    return n < 0 ? -errno : (i32) n;
}

i32 eer_Disk_write(i32 file, void *bytes, i32 from, i32 count) {
    const char *at = (const char *) EER_DATA(bytes) + from;
    while (count > 0) {
        ssize_t n = write(file, at, (size_t) count);
        if (n < 0 && errno == EINTR) continue;
        if (n < 0) return -errno;
        at += n;
        count -= (i32) n;
    }
    return 0;
}

i32 eer_Disk_close(i32 file) { return close(file) ? -errno : 0; }

i32 eer_Disk_kind(EerString *path) {
    FileInfo s;
    if (stat_path(path_text(path), &s)) return 0;
    return S_ISREG(s.st_mode) ? 1 : S_ISDIR(s.st_mode) ? 2 : 3;
}
i64 eer_Disk_size(EerString *path) {
    FileInfo s;
    return stat_path(path_text(path), &s) ? -errno : s.st_size;
}
i64 eer_Disk_modified(EerString *path) {
    FileInfo s;
    return stat_path(path_text(path), &s) ? 0 : s.st_mtime * 1000ll;
}

i32 eer_Disk_remove(EerString *path) { return remove_path(path) ? -errno : 0; }
i32 eer_Disk_makeDirectory(EerString *path) { return mkdir(path_text(path), 0777) ? -errno : 0; }
i32 eer_Disk_rename(EerString *from, EerString *to) { return rename_path(from, to) ? -errno : 0; }

/* Puts the names in a directory into an array, as far as it has room, and counts them. */
i32 eer_Disk_list(EerString *path, void *names) {
    DIR *dir = opendir(path_text(path));
    if (!dir) return -errno;
    i32 count = 0, room = EER_LENGTH(names);
    for (struct dirent *e; (e = readdir(dir));) {
        if (IS_NAME(e, ".") || IS_NAME(e, "..")) continue;
        if (count < room) EER_AT(ref, names, count) = entry_name(e);
        count++;
    }
    closedir(dir);
    return count;
}

EerString *eer_Disk_reason(i32 error) {
#ifdef _WIN32
    /* Its C library has no words for these, or others. */
    if (error == -EADDRINUSE) return text_from_c("Address already in use");
    if (error == -EADDRNOTAVAIL) return text_from_c("Cannot assign requested address");
#endif
    return text_from_c(strerror(-error));
}

EerString *eer_Disk_current(void) {
    char text[4096];
    return text_from_c(current_folder(text, sizeof text) ? text : ".");
}
