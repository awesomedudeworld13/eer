/* What a web server needs from the system: class Sockets of the standard library. Nothing here waits for
 * a slow client; only `wait` waits, until any of the connections has something to do. Errors are
 * negative error codes. */
#include "internal.h"
#include <errno.h>
#include <netdb.h>
#include <netinet/in.h>
#include <netinet/tcp.h>
#include <sys/epoll.h>
#include <sys/eventfd.h>
#include <sys/socket.h>
#include <unistd.h>

i32 eer_Sockets_listen(EerString *host, i32 port) {
    char number[16];
    snprintf(number, sizeof number, "%d", port);
    struct addrinfo hints = {.ai_socktype = SOCK_STREAM, .ai_flags = AI_PASSIVE | AI_NUMERICSERV}, *found = NULL;
    if (getaddrinfo((const char *) host->data, number, &hints, &found)) return -EADDRNOTAVAIL;
    /* "localhost" can stand for two addresses. The older kind works everywhere. */
    struct addrinfo *best = found;
    for (struct addrinfo *a = found; a; a = a->ai_next) {
        if (a->ai_family == AF_INET) {
            best = a;
            break;
        }
    }
    int error = 0, s = socket(best->ai_family, SOCK_STREAM | SOCK_NONBLOCK | SOCK_CLOEXEC, 0);
    if (s < 0) error = errno;
    else {
        setsockopt(s, SOL_SOCKET, SO_REUSEADDR, &(int) {1}, sizeof(int));
        if (bind(s, best->ai_addr, best->ai_addrlen) || listen(s, 1024)) {
            error = errno;
            close(s);
        }
    }
    freeaddrinfo(found);
    return error ? -error : s;
}

i32 eer_Sockets_port(i32 s) {
    struct sockaddr_storage a;
    socklen_t size = sizeof a;
    if (getsockname(s, (struct sockaddr *) &a, &size)) return -errno;
    return ntohs(a.ss_family == AF_INET6 ? ((struct sockaddr_in6 *) &a)->sin6_port : ((struct sockaddr_in *) &a)->sin_port);
}

i32 eer_Sockets_accept(i32 listener) {
    int s = accept4(listener, NULL, NULL, SOCK_NONBLOCK | SOCK_CLOEXEC);
    if (s < 0) return -errno;
    setsockopt(s, IPPROTO_TCP, TCP_NODELAY, &(int) {1}, sizeof(int));
    return s;
}

i32 eer_Sockets_read(i32 s, void *bytes, i32 from, i32 count) {
    ssize_t n;
    do n = recv(s, (char *) EER_DATA(bytes) + from, (size_t) count, MSG_DONTWAIT);
    while (n < 0 && errno == EINTR);
    return n < 0 ? -errno : (i32) n;
}

i32 eer_Sockets_write(i32 s, void *bytes, i32 from, i32 count) {
    ssize_t n;
    do n = send(s, (char *) EER_DATA(bytes) + from, (size_t) count, MSG_DONTWAIT | MSG_NOSIGNAL);
    while (n < 0 && errno == EINTR);
    return n < 0 ? -errno : (i32) n;
}

bool eer_Sockets_isLater(i32 error) { return error == -EAGAIN || error == -EWOULDBLOCK; }

void eer_Sockets_finish(i32 s) { shutdown(s, SHUT_WR); }

/* Also for what `poller` and `bell` return. */
void eer_Sockets_close(i32 s) { close(s); }

/* ----- waiting for many at once ----- */

i32 eer_Sockets_poller(void) {
    int p = epoll_create1(EPOLL_CLOEXEC);
    return p < 0 ? -errno : p;
}

/* Something to wait for that `wake` sets off. */
i32 eer_Sockets_bell(void) {
    int b = eventfd(0, EFD_NONBLOCK | EFD_CLOEXEC);
    return b < 0 ? -errno : b;
}

void eer_Sockets_ring(i32 bell) {
    ssize_t n = write(bell, &(u64) {1}, sizeof(u64));
    (void) n;
}

/* With `once`, it is reported to one thread, and then no more until `watch` is called again. */
i32 eer_Sockets_watch(i32 poller, i32 s, bool is_new, bool once, bool to_write) {
    struct epoll_event e = {.events = (to_write ? EPOLLOUT : EPOLLIN) | (once ? EPOLLONESHOT : 0), .data.fd = s};
    return epoll_ctl(poller, is_new ? EPOLL_CTL_ADD : EPOLL_CTL_MOD, s, &e) ? -errno : 0;
}

/* Returns what is ready, or a negative number if nothing is. */
i32 eer_Sockets_wait(i32 poller, i32 millis) {
    struct epoll_event e;
    int n = epoll_wait(poller, &e, 1, millis);
    return n == 1 ? e.data.fd : -1;
}
