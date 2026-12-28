/* What a web server needs from Windows: class Sockets. sockets.c is the same for Linux.
 *
 * `select` and its successors look at each connection whenever they are called. This is slow with many of
 * them. So this asks the driver behind all sockets directly, as the libraries of Node.js and Rust do:
 * it reports once when something is ready, to a port at which any number of threads wait. */
#include <ws2tcpip.h>
#include <winternl.h>

/* Only loaded when a program starts a server. */
#define SOCKET_FUNCTIONS(X) X(WSAStartup) X(WSASocketW) X(WSAIoctl) X(WSAGetLastError) X(getaddrinfo) \
    X(freeaddrinfo) X(ioctlsocket) X(setsockopt) X(bind) X(listen) X(closesocket) X(getsockname) X(accept) \
    X(recv) X(send) X(shutdown)
static struct {
#define X(name) __typeof__(&name) name;
    SOCKET_FUNCTIONS(X)
#undef X
    __typeof__(&NtCreateFile) NtCreateFile;
    __typeof__(&NtDeviceIoControlFile) NtDeviceIoControlFile;
    bool is_there;
} net;

static BOOL CALLBACK load_net(INIT_ONCE *once, void *unused, void **result) {
    HMODULE library = LoadLibraryExW(L"ws2_32.dll", NULL, LOAD_LIBRARY_SEARCH_SYSTEM32), nt = GetModuleHandleW(L"ntdll.dll");
    if (!library || !nt) return TRUE;
#define X(name) if (!(net.name = (__typeof__(&name)) (void *) GetProcAddress(library, #name))) return TRUE;
    SOCKET_FUNCTIONS(X)
#undef X
    net.NtCreateFile = (__typeof__(&NtCreateFile)) (void *) GetProcAddress(nt, "NtCreateFile");
    net.NtDeviceIoControlFile = (__typeof__(&NtDeviceIoControlFile)) (void *) GetProcAddress(nt, "NtDeviceIoControlFile");
    WSADATA data;
    net.is_there = net.NtCreateFile && net.NtDeviceIoControlFile && !net.WSAStartup(MAKEWORD(2, 2), &data);
    return TRUE;
}

static i32 net_error(void) {
    switch (net.WSAGetLastError()) {
        case WSAEWOULDBLOCK: return -EAGAIN;
        case WSAEADDRINUSE: return -EADDRINUSE;
        case WSAEADDRNOTAVAIL: return -EADDRNOTAVAIL;
        case WSAEACCES: return -EACCES;
        case WSAEMFILE: case WSAENOBUFS: return -EMFILE;
        case WSAECONNRESET: case WSAECONNABORTED: return -ECONNRESET;
        default: return -EIO;
    }
}

/* ----- sockets ----- */

/* Numbers of sockets fit into 32 bits, and are multiples of 4, as those of all things of the system are.
 * So the numbers of pollers and bells end differently. */
#define POLLER 1
#define BELL 3

i32 eer_Sockets_listen(EerString *host, i32 port) {
    static INIT_ONCE once = INIT_ONCE_STATIC_INIT;
    InitOnceExecuteOnce(&once, load_net, NULL, NULL);
    if (!net.is_there) return -ENOSYS;
    char number[16];
    snprintf(number, sizeof number, "%d", port);
    struct addrinfo hints = {.ai_socktype = SOCK_STREAM, .ai_flags = AI_PASSIVE | AI_NUMERICSERV}, *found = NULL;
    if (net.getaddrinfo((const char *) host->data, number, &hints, &found)) return -EADDRNOTAVAIL;
    /* "localhost" can stand for two addresses. The older kind works everywhere. */
    struct addrinfo *best = found;
    for (struct addrinfo *a = found; a; a = a->ai_next) {
        if (a->ai_family == AF_INET) {
            best = a;
            break;
        }
    }
    i32 error = 0;
    SOCKET s = net.WSASocketW(best->ai_family, SOCK_STREAM, IPPROTO_TCP, NULL, 0, WSA_FLAG_OVERLAPPED | WSA_FLAG_NO_HANDLE_INHERIT);
    if (s == INVALID_SOCKET) error = net_error();
    else {
        /* Without this, another program could take the port over. */
        net.setsockopt(s, SOL_SOCKET, SO_EXCLUSIVEADDRUSE, (const char *) &(BOOL) {TRUE}, sizeof(BOOL));
        if (net.ioctlsocket(s, FIONBIO, &(u_long) {1}) || net.bind(s, best->ai_addr, (int) best->ai_addrlen) || net.listen(s, SOMAXCONN)) {
            error = net_error();
            net.closesocket(s);
        }
    }
    net.freeaddrinfo(found);
    return error ? error : (i32) s;
}

i32 eer_Sockets_port(i32 s) {
    struct sockaddr_storage a;
    int size = sizeof a;
    if (net.getsockname((SOCKET) s, (struct sockaddr *) &a, &size)) return net_error();
    u16 port = a.ss_family == AF_INET6 ? ((struct sockaddr_in6 *) &a)->sin6_port : ((struct sockaddr_in *) &a)->sin_port;
    return (u16) (port << 8 | port >> 8);
}

i32 eer_Sockets_accept(i32 listener) {
    SOCKET s = net.accept((SOCKET) listener, NULL, NULL);
    if (s == INVALID_SOCKET) return net_error();
    SetHandleInformation((HANDLE) s, HANDLE_FLAG_INHERIT, 0);
    net.ioctlsocket(s, FIONBIO, &(u_long) {1});
    net.setsockopt(s, IPPROTO_TCP, TCP_NODELAY, (const char *) &(BOOL) {TRUE}, sizeof(BOOL));
    return (i32) s;
}

i32 eer_Sockets_read(i32 s, void *bytes, i32 from, i32 count) {
    int n = net.recv((SOCKET) s, (char *) EER_DATA(bytes) + from, count, 0);
    return n < 0 ? net_error() : n;
}

i32 eer_Sockets_write(i32 s, void *bytes, i32 from, i32 count) {
    /* Windows would take any size at once, and keep a copy of all of it. */
    int n = net.send((SOCKET) s, (const char *) EER_DATA(bytes) + from, count < 1 << 18 ? count : 1 << 18, 0);
    return n < 0 ? net_error() : n;
}

bool eer_Sockets_isLater(i32 error) { return error == -EAGAIN; }

void eer_Sockets_finish(i32 s) { net.shutdown((SOCKET) s, SD_SEND); }

/* ----- waiting for many at once ----- */

/* What the driver of the sockets understands. */
#define DRIVER_POLL 0x12024
enum {CAN_READ = 0x01, CAN_SEND = 0x04, HAS_ENDED = 0x08, IS_BROKEN = 0x10, IS_CLOSED = 0x20, CAN_ACCEPT = 0x80};
typedef struct DriverPoll {
    LARGE_INTEGER timeout;
    ULONG count, exclusive;
    HANDLE socket;
    ULONG events;
    LONG status;
} DriverPoll;

/* A question that the driver has not answered yet. */
typedef struct Watch {
    IO_STATUS_BLOCK state;
    DriverPoll question;
    i32 socket;
    bool once;
} Watch;

typedef struct Poller {
    HANDLE port, driver;
    _Atomic i32 watches; /* how many there are */
} Poller;

/* A program has few servers. */
static Poller pollers[256];
static _Atomic i32 bell_of[256]; /* the poller that a bell belongs to, plus 1; -1 if it has none yet */
static SRWLOCK pollers_lock = SRWLOCK_INIT;

i32 eer_Sockets_poller(void) {
    i32 result = -EMFILE;
    AcquireSRWLockExclusive(&pollers_lock);
    for (i32 i = 0; i < 256; i++) {
        Poller *p = &pollers[i];
        if (p->port) continue;
        WCHAR text[] = L"\\Device\\Afd\\Eer";
        UNICODE_STRING name = {.Length = sizeof text - sizeof *text, .MaximumLength = sizeof text, .Buffer = text};
        OBJECT_ATTRIBUTES attributes = {.Length = sizeof attributes, .ObjectName = &name};
        IO_STATUS_BLOCK state;
        HANDLE driver = NULL, port = NULL;
        if (!net.NtCreateFile(&driver, SYNCHRONIZE, &attributes, &state, NULL, 0, FILE_SHARE_READ | FILE_SHARE_WRITE, 1 /* open */, 0, NULL, 0)) {
            port = CreateIoCompletionPort(driver, NULL, 0, 0);
            if (!port) CloseHandle(driver);
        }
        if (port) {
            *p = (Poller) {.port = port, .driver = driver};
            result = i * 4 + POLLER;
        } else result = -EIO;
        break;
    }
    ReleaseSRWLockExclusive(&pollers_lock);
    return result;
}

/* Something to wait for that `wake` sets off. */
i32 eer_Sockets_bell(void) {
    for (i32 i = 0; i < 256; i++) {
        i32 none = 0;
        if (atomic_compare_exchange_strong(&bell_of[i], &none, -1)) return i * 4 + BELL;
    }
    return -EMFILE;
}

/* The port gets a message from nobody, which stands for the bell. */
static void ring_at(i32 poller, i32 bell) { PostQueuedCompletionStatus(pollers[poller].port, 0, (ULONG_PTR) bell, NULL); }

void eer_Sockets_ring(i32 bell) {
    i32 poller = atomic_load(&bell_of[bell / 4]);
    if (poller > 0) ring_at(poller - 1, bell);
}

static bool ask(Poller *p, Watch *w) {
    /* The driver writes its answer over the question. */
    w->question.timeout.QuadPart = INT64_MAX;
    w->question.count = 1;
    w->question.status = 0;
    DriverPoll *q = &w->question;
    LONG status = net.NtDeviceIoControlFile(p->driver, NULL, NULL, w, &w->state, DRIVER_POLL, q, sizeof *q, q, sizeof *q);
    return status >= 0; /* also if the answer is there already: it comes to the port, too */
}

/* With `once`, it is reported to one thread, and then no more until `watch` is called again. */
i32 eer_Sockets_watch(i32 poller, i32 s, bool is_new, bool once, bool to_write) {
    Poller *p = &pollers[poller / 4];
    if (s % 4 == BELL) {
        atomic_store(&bell_of[s / 4], poller / 4 + 1);
        return 0;
    }
    Watch *w = calloc(1, sizeof *w);
    if (!w) return -ENOMEM;
    /* Other software can put itself around a socket. The driver only knows the real one. */
    SOCKET real = (SOCKET) s;
    DWORD size;
    if (net.WSAIoctl((SOCKET) s, 0x48000022 /* SIO_BASE_HANDLE */, NULL, 0, &real, sizeof real, &size, NULL, NULL)) real = (SOCKET) s;
    w->question.socket = (HANDLE) real;
    w->question.events = (to_write ? CAN_SEND : CAN_READ | CAN_ACCEPT | HAS_ENDED) | IS_BROKEN | IS_CLOSED;
    w->socket = s;
    w->once = once;
    atomic_fetch_add(&p->watches, 1);
    if (ask(p, w)) return 0;
    atomic_fetch_sub(&p->watches, 1);
    free(w);
    return -EIO;
}

/* Returns the next one that is ready, or a negative number if nothing is. */
static i32 next_ready(i32 poller, DWORD millis) {
    Poller *p = &pollers[poller / 4];
    ULONGLONG end = GetTickCount64() + millis;
    while (true) {
        DWORD size;
        ULONG_PTR key = 0;
        OVERLAPPED *answer = NULL;
        ULONGLONG now = GetTickCount64();
        GetQueuedCompletionStatus(p->port, &size, &key, &answer, now < end ? (DWORD) (end - now) : 0);
        if (!answer) {
            if (!key) return -1;
            ring_at(poller / 4, (i32) key); /* it goes on ringing, for the other threads */
            return (i32) key;
        }
        Watch *w = (Watch *) answer;
        i32 s = w->socket;
        bool is_closed = w->state.Status < 0 || w->question.count == 0 || (w->question.events & IS_CLOSED);
        if (!is_closed && !w->once) {
            w->question.events = CAN_READ | CAN_ACCEPT | HAS_ENDED | IS_BROKEN | IS_CLOSED;
            if (ask(p, w)) return s;
        }
        atomic_fetch_sub(&p->watches, 1);
        free(w);
        if (!is_closed) return s;
    }
}

i32 eer_Sockets_wait(i32 poller, i32 millis) { return next_ready(poller, (DWORD) millis); }

/* Closes a socket, a poller or a bell. The sockets have to be closed before their poller. */
void eer_Sockets_close(i32 s) {
    if (s % 4 == BELL) {
        atomic_store(&bell_of[s / 4], 0);
        return;
    }
    if (s % 4 != POLLER) {
        net.closesocket((SOCKET) s);
        return;
    }
    /* The driver reports the end of all watches. Until then, it may write to their memory. */
    Poller *p = &pollers[s / 4];
    for (int tries = 0; atomic_load(&p->watches) > 0 && tries < 1000; tries++) {
        DWORD size;
        ULONG_PTR key;
        OVERLAPPED *answer = NULL;
        GetQueuedCompletionStatus(p->port, &size, &key, &answer, 10);
        if (!answer) continue;
        atomic_fetch_sub(&p->watches, 1);
        free(answer);
    }
    AcquireSRWLockExclusive(&pollers_lock);
    CloseHandle(p->driver);
    CloseHandle(p->port);
    p->port = NULL;
    ReleaseSRWLockExclusive(&pollers_lock);
}
