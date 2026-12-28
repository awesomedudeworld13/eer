/* Web requests and the web server do not work on Windows yet. These say so: see web.c and sockets.c. */

i64 eer_Web_send(EerString *url, EerString *method, EerString *headers, void *body, bool has_body, i32 timeout) { return 1; }
i32 eer_Web_error(i64 answer) { return -1; }
i32 eer_Web_status(i64 answer) { return 0; }
i32 eer_Web_size(i64 answer, i32 part) { return 0; }
void eer_Web_copy(i64 answer, i32 part, void *to) {}
void eer_Web_free(i64 answer) {}

i32 eer_Sockets_listen(EerString *host, i32 port) { return -ENOSYS; }
i32 eer_Sockets_port(i32 s) { return -ENOSYS; }
i32 eer_Sockets_accept(i32 listener) { return -ENOSYS; }
i32 eer_Sockets_read(i32 s, void *bytes, i32 from, i32 count) { return -ENOSYS; }
i32 eer_Sockets_write(i32 s, void *bytes, i32 from, i32 count) { return -ENOSYS; }
bool eer_Sockets_isLater(i32 error) { return false; }
void eer_Sockets_finish(i32 s) {}
i32 eer_Sockets_poller(void) { return -ENOSYS; }
i32 eer_Sockets_bell(void) { return -ENOSYS; }
void eer_Sockets_ring(i32 bell) {}
i32 eer_Sockets_watch(i32 poller, i32 s, bool is_new, bool once, bool to_write) { return -ENOSYS; }
i32 eer_Sockets_wait(i32 poller, i32 millis) { return -ENOSYS; }
