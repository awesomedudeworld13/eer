/* Files: class Disk of the standard library. Errors are negative error codes. */
#include "internal.h"
#include <dirent.h>
#include <errno.h>
#include <fcntl.h>
#include <sys/stat.h>
#include <unistd.h>

static const char *path_text(const EerString *s) { return (const char *) s->data; }

i32 eer_Disk_open(EerString *path, i32 how) {
    static const int flags[] = {
        O_RDONLY, O_WRONLY | O_CREAT | O_TRUNC, O_WRONLY | O_CREAT | O_APPEND, O_WRONLY | O_CREAT | O_EXCL
    };
    int file = open(path_text(path), flags[how] | O_CLOEXEC, 0666);
    return file < 0 ? -errno : file;
}

i32 eer_Disk_read(i32 file, void *bytes, i32 from, i32 count) {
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
    struct stat s;
    if (stat(path_text(path), &s)) return 0;
    return S_ISREG(s.st_mode) ? 1 : S_ISDIR(s.st_mode) ? 2 : 3;
}
i64 eer_Disk_size(EerString *path) {
    struct stat s;
    return stat(path_text(path), &s) ? -errno : s.st_size;
}
i64 eer_Disk_modified(EerString *path) {
    struct stat s;
    return stat(path_text(path), &s) ? 0 : s.st_mtime * 1000ll;
}

i32 eer_Disk_remove(EerString *path) { return remove(path_text(path)) ? -errno : 0; }
i32 eer_Disk_makeDirectory(EerString *path) { return mkdir(path_text(path), 0777) ? -errno : 0; }
i32 eer_Disk_rename(EerString *from, EerString *to) { return rename(path_text(from), path_text(to)) ? -errno : 0; }

static EerString *text_from_c(const char *text) { return eer_string_checked(text, (i32) strlen(text)); }

/* Puts the names in a directory into an array, as far as it has room, and counts them. */
i32 eer_Disk_list(EerString *path, void *names) {
    DIR *dir = opendir(path_text(path));
    if (!dir) return -errno;
    i32 count = 0, room = EER_LENGTH(names);
    for (struct dirent *e; (e = readdir(dir));) {
        if (!strcmp(e->d_name, ".") || !strcmp(e->d_name, "..")) continue;
        if (count < room) EER_AT(ref, names, count) = text_from_c(e->d_name);
        count++;
    }
    closedir(dir);
    return count;
}

EerString *eer_Disk_reason(i32 error) { return text_from_c(strerror(-error)); }

EerString *eer_Disk_current(void) {
    char text[4096];
    return text_from_c(getcwd(text, sizeof text) ? text : ".");
}
