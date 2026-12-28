/* Web requests: class Web of the standard library.
 *
 * `run_request` does the work: with libcurl here, and in windows_web.c with what Windows has. */
#include "internal.h"
#include <limits.h>
#include <stdlib.h>

typedef struct Bytes {
    char *data;
    size_t size, room;
} Bytes;

typedef struct Answer {
    Bytes parts[4]; /* the body, the headers, the final address, and what went wrong */
    i32 error;      /* 0, a number of libcurl, or -1 without the library */
    i32 status;
#ifdef _WIN32
    char *reading;  /* where the next part of the body goes */
#endif
} Answer;

static bool add_bytes(Bytes *to, const char *from, size_t count) {
    if (count > (size_t) INT_MAX - 64 - to->size) return false; /* no array could hold it */
    if (to->size + count > to->room) {
        size_t room = to->room * 2 > to->size + count ? to->room * 2 : to->size + count + 256;
        char *data = realloc(to->data, room);
        if (!data) return false;
        to->data = data;
        to->room = room;
    }
    memcpy(to->data + to->size, from, count);
    to->size += count;
    return true;
}

#ifdef _WIN32
#include "windows_web.c"
#else

/* libcurl does the work, because encryption is nothing to write again. It is only loaded when a program
 * asks for a page, so others do not need it, and compiling needs no header files. That is why its
 * constants are repeated here; they never change. */
#include <dlfcn.h>
#include <pthread.h>
#include <signal.h>

enum {
    CURL_WRITEDATA = 10001, CURL_URL = 10002, CURL_ERRORBUFFER = 10010, CURL_POSTFIELDS = 10015,
    CURL_USERAGENT = 10018, CURL_HTTPHEADER = 10023, CURL_HEADERDATA = 10029, CURL_CUSTOMREQUEST = 10036,
    CURL_CAINFO = 10065, CURL_ACCEPT_ENCODING = 10102, CURL_WRITEFUNCTION = 20011, CURL_HEADERFUNCTION = 20079,
    CURL_POSTFIELDSIZE_LARGE = 30120, CURL_NOBODY = 44, CURL_POST = 47, CURL_FOLLOWLOCATION = 52,
    CURL_MAXREDIRS = 68, CURL_NOSIGNAL = 99, CURL_TIMEOUT_MS = 155, CURL_CONNECTTIMEOUT_MS = 156,
    CURL_PROTOCOLS = 181, CURL_REDIR_PROTOCOLS = 182,
    CURL_GET_URL = 0x100001, CURL_GET_STATUS = 0x200002,
    CURL_HTTP_OR_HTTPS = 3, CURL_EVERYTHING = 3, CURL_NO_MEMORY = 27
};

static struct {
    bool is_there;
    int (*global_init)(long);
    void *(*init)(void);
    void (*reset)(void *);
    void (*cleanup)(void *);
    int (*setopt)(void *, int, ...);
    int (*getinfo)(void *, int, ...);
    int (*perform)(void *);
    const char *(*strerror)(int);
    void *(*append)(void *, const char *);
    void (*free_all)(void *);
} curl;

static void load_curl(void) {
    static const char *const names[] = {
        "libcurl.so.4", "libcurl-gnutls.so.4", "libcurl-nss.so.4", "libcurl.so", "libcurl.4.dylib", "libcurl.dylib"
    };
    void *library = NULL;
    for (size_t i = 0; !library && i < sizeof names / sizeof *names; i++) library = dlopen(names[i], RTLD_NOW | RTLD_LOCAL);
    if (!library) return;
#define LOAD(field, name) (*(void **) &curl.field = dlsym(library, name))
    curl.is_there = LOAD(global_init, "curl_global_init") && LOAD(init, "curl_easy_init") && LOAD(reset, "curl_easy_reset")
        && LOAD(cleanup, "curl_easy_cleanup") && LOAD(setopt, "curl_easy_setopt") && LOAD(getinfo, "curl_easy_getinfo")
        && LOAD(perform, "curl_easy_perform") && LOAD(strerror, "curl_easy_strerror")
        && LOAD(append, "curl_slist_append") && LOAD(free_all, "curl_slist_free_all") && !curl.global_init(CURL_EVERYTHING);
#undef LOAD
}

/* ----- connections to use again ----- */

/* A handle keeps its connections open. The next request to the same server is then much faster. */
static pthread_mutex_t handles_lock = PTHREAD_MUTEX_INITIALIZER;
static void *handles[16];
static int handle_count;

static void *take_handle(void) {
    void *handle = NULL;
    pthread_mutex_lock(&handles_lock);
    if (handle_count > 0) handle = handles[--handle_count];
    pthread_mutex_unlock(&handles_lock);
    return handle ? handle : curl.init();
}

static void give_handle(void *handle) {
    curl.reset(handle);
    pthread_mutex_lock(&handles_lock);
    bool has_room = handle_count < (int) (sizeof handles / sizeof *handles);
    if (has_room) handles[handle_count++] = handle;
    pthread_mutex_unlock(&handles_lock);
    if (!has_room) curl.cleanup(handle);
}

/* ----- requests ----- */

static size_t on_body(char *data, size_t one, size_t count, void *answer) {
    return add_bytes(&((Answer *) answer)->parts[0], data, one * count) ? one * count : 0;
}

static size_t on_header(char *data, size_t one, size_t count, void *answer) {
    Bytes *headers = &((Answer *) answer)->parts[1];
    /* Every answer on the way has headers. Those of the last one count. */
    if (count >= 5 && !memcmp(data, "HTTP/", 5)) headers->size = 0;
    return add_bytes(headers, data, one * count) ? one * count : 0;
}

static void *header_list(const char *lines) {
    void *list = NULL;
    char *copy = strdup(lines);
    for (char *line = copy, *end; line && *line; line = end + 1) {
        if (!(end = strchr(line, '\n'))) break;
        *end = 0;
        void *longer = curl.append(list, line);
        if (longer) list = longer;
    }
    free(copy);
    return list;
}

/* If a server hangs up while we send, the system would end the program with SIGPIPE. */
static int perform_quietly(void *c) {
    sigset_t pipe, old, waiting;
    sigemptyset(&pipe);
    sigaddset(&pipe, SIGPIPE);
    sigpending(&waiting);
    bool was_waiting = sigismember(&waiting, SIGPIPE);
    pthread_sigmask(SIG_BLOCK, &pipe, &old);
    int error = curl.perform(c);
    if (!was_waiting) while (sigtimedwait(&pipe, NULL, &(struct timespec) {0}) > 0) {}
    pthread_sigmask(SIG_SETMASK, &old, NULL);
    return error;
}

static void run_request(Answer *a, const char *url, const char *method, const char *headers, const void *body, i32 timeout) {
    static pthread_once_t once = PTHREAD_ONCE_INIT;
    pthread_once(&once, load_curl);
    if (!curl.is_there) {
        a->error = -1;
        return;
    }
    void *c = take_handle();
    if (!c) {
        a->error = CURL_NO_MEMORY;
        return;
    }
    char problem[256] = "";
    void *list = header_list(headers);
    curl.setopt(c, CURL_URL, url);
    curl.setopt(c, CURL_ERRORBUFFER, problem);
    curl.setopt(c, CURL_WRITEFUNCTION, on_body);
    curl.setopt(c, CURL_WRITEDATA, a);
    curl.setopt(c, CURL_HEADERFUNCTION, on_header);
    curl.setopt(c, CURL_HEADERDATA, a);
    curl.setopt(c, CURL_USERAGENT, "eer");
    curl.setopt(c, CURL_ACCEPT_ENCODING, "");
    curl.setopt(c, CURL_PROTOCOLS, (long) CURL_HTTP_OR_HTTPS);
    curl.setopt(c, CURL_REDIR_PROTOCOLS, (long) CURL_HTTP_OR_HTTPS);
    curl.setopt(c, CURL_FOLLOWLOCATION, 1L);
    curl.setopt(c, CURL_MAXREDIRS, 10L);
    curl.setopt(c, CURL_NOSIGNAL, 1L);
    curl.setopt(c, CURL_TIMEOUT_MS, (long) timeout);
    curl.setopt(c, CURL_CONNECTTIMEOUT_MS, (long) timeout);
    /* The same variables that the program `curl` and OpenSSL look at. */
    const char *certificates = getenv("CURL_CA_BUNDLE");
    if (!certificates || !*certificates) certificates = getenv("SSL_CERT_FILE");
    if (certificates && *certificates) curl.setopt(c, CURL_CAINFO, certificates);
    if (list) curl.setopt(c, CURL_HTTPHEADER, list);
    if (body) {
        curl.setopt(c, CURL_POST, 1L);
        curl.setopt(c, CURL_POSTFIELDS, (const char *) EER_DATA(body));
        curl.setopt(c, CURL_POSTFIELDSIZE_LARGE, (i64) EER_LENGTH(body));
    }
    /* A POST turns into a GET after some redirects, but only if its name is not set here. */
    if (!strcmp(method, "HEAD")) curl.setopt(c, CURL_NOBODY, 1L);
    else if (strcmp(method, body ? "POST" : "GET")) curl.setopt(c, CURL_CUSTOMREQUEST, method);

    a->error = perform_quietly(c);
    long status = 0;
    const char *address = NULL;
    curl.getinfo(c, CURL_GET_STATUS, &status);
    curl.getinfo(c, CURL_GET_URL, &address);
    a->status = (i32) status;
    if (address) add_bytes(&a->parts[2], address, strlen(address));
    if (a->error) {
        const char *why = *problem ? problem : curl.strerror(a->error);
        add_bytes(&a->parts[3], why, strlen(why));
    }
    give_handle(c);
    curl.free_all(list);
}

#endif

/* ----- for class Web ----- */

/* Returns an `Answer`, which has to be given to `free`. */
i64 eer_Web_send(EerString *url, EerString *method, EerString *headers, void *body, bool has_body, i32 timeout) {
    Answer *a = calloc(1, sizeof *a);
    if (!a) return 0;
    run_request(a, (const char *) url->data, (const char *) method->data, (const char *) headers->data, has_body ? body : NULL, timeout);
    return (i64) (intptr_t) a;
}

i32 eer_Web_error(i64 answer) { return ((Answer *) (intptr_t) answer)->error; }
i32 eer_Web_status(i64 answer) { return ((Answer *) (intptr_t) answer)->status; }
i32 eer_Web_size(i64 answer, i32 part) { return (i32) ((Answer *) (intptr_t) answer)->parts[part].size; }

void eer_Web_copy(i64 answer, i32 part, void *to) {
    Bytes *b = &((Answer *) (intptr_t) answer)->parts[part];
    if (b->size) memcpy(EER_DATA(to), b->data, b->size);
}

void eer_Web_free(i64 answer) {
    Answer *a = (Answer *) (intptr_t) answer;
    for (int i = 0; i < 4; i++) free(a->parts[i].data);
    free(a);
}
