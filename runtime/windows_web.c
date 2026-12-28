/* Web requests on Windows. This is a part of web.c.
 *
 * Windows has all that is needed, encryption included: WinHTTP. It is only loaded when a program asks
 * for a page. Each step of a request runs in the background, and `on_event` hears when it is done. This
 * way, the time for all of it can be limited exactly. */
#include <winhttp.h>

/* The functions of WinHTTP and one more, with the types from the headers. */
#define HTTP_FUNCTIONS(X) X(WinHttpOpen) X(WinHttpSetOption) X(WinHttpSetStatusCallback) X(WinHttpSetTimeouts) \
    X(WinHttpConnect) X(WinHttpOpenRequest) X(WinHttpAddRequestHeaders) X(WinHttpSendRequest) \
    X(WinHttpReceiveResponse) X(WinHttpQueryHeaders) X(WinHttpReadData) X(WinHttpCloseHandle)
static struct {
#define X(name) __typeof__(&name) name;
    HTTP_FUNCTIONS(X)
#undef X
    HRESULT (WINAPI *UrlCombineW)(const WCHAR *, const WCHAR *, WCHAR *, DWORD *, DWORD);
    /* Only since 2020. Without the flag that says so, the texts are plain bytes. */
    DWORD (WINAPI *WinHttpAddRequestHeadersEx)(HINTERNET, DWORD, ULONGLONG, ULONGLONG, DWORD, const char *const [2]);
    HMODULE library;
    HINTERNET session; /* keeps the connections, for the next request to the same server; NULL if it does not work */
} http;

/* These have the numbers of libcurl, because Web.reason knows them. */
enum {NOT_ON_THE_WEB = 1, BAD_ADDRESS = 3, NO_SERVER = 6, NO_CONNECTION = 7, TOO_LARGE = 23, NO_MEMORY = 27,
    TOO_LATE = 28, IN_A_CIRCLE = 47, OTHER_PROBLEM = 56, NOT_SAFE = 60};

#define MOST_REDIRECTS 10

/* ----- text ----- */

/* Both return memory for `free`, or NULL. */
static WCHAR *to_wide(const char *text, int size) {
    int count = MultiByteToWideChar(CP_UTF8, 0, text, size, NULL, 0);
    WCHAR *wide = malloc(((size_t) count + 1) * sizeof *wide);
    if (wide) wide[MultiByteToWideChar(CP_UTF8, 0, text, size, wide, count)] = 0;
    return wide;
}
static char *from_wide(const WCHAR *wide, int size) {
    int count = WideCharToMultiByte(CP_UTF8, 0, wide, size, NULL, 0, NULL, NULL);
    char *text = malloc((size_t) count + 1);
    if (text) text[WideCharToMultiByte(CP_UTF8, 0, wide, size, text, count, NULL, NULL)] = 0;
    return text;
}

static bool add_text(Bytes *to, const char *text) { return add_bytes(to, text, strlen(text)); }

/* ----- the session ----- */

/* The usual variables, or what is set in Windows. */
static void open_session(void) {
    char servers[2100] = "", *own = getenv("no_proxy");
    const char *all = getenv("all_proxy"), *kinds[] = {"http", "https"};
    for (int i = 0; i < 2; i++) {
        char name[16];
        snprintf(name, sizeof name, "%s_proxy", kinds[i]);
        const char *server = getenv(name), *after;
        if (!server || !*server) server = all;
        if (!server || !*server) continue;
        if ((after = strstr(server, "://"))) server = after + 3;
        size_t used = strlen(servers);
        snprintf(servers + used, sizeof servers - used, "%s%s=%.*s", used ? ";" : "", kinds[i],
            (int) (strcspn(server, "/") < 1000 ? strcspn(server, "/") : 1000), server);
    }
    /* `.example.com` and `example.com` stand for all servers below, too. Here, that takes a star. */
    Bytes except = {0};
    for (const char *p = own ? own : ""; *servers && *p;) {
        size_t size = strcspn(p, ", ");
        const char *name = p + (*p == '.');
        size_t length = size - (size_t) (*p == '.');
        if (length) {
            if (except.size) add_text(&except, ";");
            add_bytes(&except, name, length);
            if (*name != '*') {
                add_text(&except, ";*.");
                add_bytes(&except, name, length);
            }
        }
        p += size + (p[size] != 0);
    }
    WCHAR *proxy = to_wide(servers, -1), *bypass = to_wide(except.data ? except.data : "", (int) except.size);
    http.session = http.WinHttpOpen(L"eer", *servers ? WINHTTP_ACCESS_TYPE_NAMED_PROXY : WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY,
        *servers ? proxy : NULL, *servers && except.size ? bypass : NULL, WINHTTP_FLAG_ASYNC);
    free(proxy), free(bypass), free(except.data);
}

static BOOL CALLBACK load_http(INIT_ONCE *once, void *unused, void **result) {
    HMODULE library = http.library = LoadLibraryExW(L"winhttp.dll", NULL, LOAD_LIBRARY_SEARCH_SYSTEM32);
    HMODULE shell = LoadLibraryExW(L"shlwapi.dll", NULL, LOAD_LIBRARY_SEARCH_SYSTEM32);
    if (!library || !shell) return TRUE;
#define X(name) if (!(http.name = (__typeof__(&name)) (void *) GetProcAddress(library, #name))) return TRUE;
    HTTP_FUNCTIONS(X)
#undef X
    http.UrlCombineW = (__typeof__(http.UrlCombineW)) (void *) GetProcAddress(shell, "UrlCombineW");
    http.WinHttpAddRequestHeadersEx = (__typeof__(http.WinHttpAddRequestHeadersEx)) (void *) GetProcAddress(library, "WinHttpAddRequestHeadersEx");
    if (http.UrlCombineW) open_session();
    return TRUE;
}

/* ----- one step after the other ----- */

typedef struct Call {
    HANDLE done, closed;
    DWORD error, count;
    DWORD unsafe;  /* what is wrong with the certificate */
    bool is_new;   /* the connection was made for this request */
    bool has_answer;
    ULONGLONG end; /* when the time is over */
} Call;

static void CALLBACK on_event(HINTERNET handle, DWORD_PTR context, DWORD event, void *info, DWORD size) {
    Call *c = (Call *) context;
    if (!c) return;
    switch (event) {
        case WINHTTP_CALLBACK_STATUS_SECURE_FAILURE:
            c->unsafe = *(DWORD *) info;
            return;
        case WINHTTP_CALLBACK_STATUS_CONNECTED_TO_SERVER:
            c->is_new = true;
            return;
        case WINHTTP_CALLBACK_STATUS_HANDLE_CLOSING: /* the last one */
            SetEvent(c->closed);
            return;
        case WINHTTP_CALLBACK_STATUS_REQUEST_ERROR:
            c->error = ((WINHTTP_ASYNC_RESULT *) info)->dwError;
            break;
        case WINHTTP_CALLBACK_STATUS_READ_COMPLETE:
            c->count = size;
            break;
        case WINHTTP_CALLBACK_STATUS_HEADERS_AVAILABLE:
            c->has_answer = true;
            break;
        case WINHTTP_CALLBACK_STATUS_SENDREQUEST_COMPLETE:
            break;
        default:
            return;
    }
    SetEvent(c->done);
}

/* Waits for a step that has begun, if it has. Returns 0 or an error of Windows. */
static DWORD wait_for(Call *c, BOOL has_begun) {
    if (!has_begun) return GetLastError();
    ULONGLONG now = GetTickCount64();
    if (WaitForSingleObject(c->done, now < c->end ? (DWORD) (c->end - now) : 0)) return ERROR_WINHTTP_TIMEOUT;
    return c->error;
}

/* Says what an error of Windows means. */
static void fail(Answer *a, DWORD error, DWORD unsafe) {
    switch (error) {
        case ERROR_WINHTTP_TIMEOUT: a->error = TOO_LATE; return;
        case ERROR_WINHTTP_NAME_NOT_RESOLVED: a->error = NO_SERVER; return;
        case ERROR_WINHTTP_CANNOT_CONNECT: a->error = NO_CONNECTION; return;
        case ERROR_WINHTTP_INVALID_URL: a->error = BAD_ADDRESS; return;
        case ERROR_NOT_ENOUGH_MEMORY: a->error = NO_MEMORY; return;
        case ERROR_WINHTTP_SECURE_FAILURE: case ERROR_WINHTTP_SECURE_CHANNEL_ERROR: a->error = NOT_SAFE; break;
        default: a->error = OTHER_PROBLEM;
    }
    const char *why = unsafe & WINHTTP_CALLBACK_STATUS_FLAG_CERT_DATE_INVALID ? "its certificate has expired, or the clock of this computer is wrong"
        : unsafe & WINHTTP_CALLBACK_STATUS_FLAG_CERT_CN_INVALID ? "its certificate is for another server"
        : unsafe & WINHTTP_CALLBACK_STATUS_FLAG_INVALID_CA ? "nobody that Windows trusts has signed its certificate"
        : unsafe & (WINHTTP_CALLBACK_STATUS_FLAG_CERT_REVOKED | WINHTTP_CALLBACK_STATUS_FLAG_INVALID_CERT) ? "its certificate is not valid"
        : error == ERROR_WINHTTP_CONNECTION_ERROR ? "the server hung up before the end of its answer"
        : error == ERROR_WINHTTP_INVALID_SERVER_RESPONSE ? "the answer makes no sense" : NULL;
    if (why) {
        add_text(&a->parts[3], why);
        return;
    }
    WCHAR wide[512];
    DWORD size = FormatMessageW(FORMAT_MESSAGE_FROM_HMODULE | FORMAT_MESSAGE_FROM_SYSTEM | FORMAT_MESSAGE_IGNORE_INSERTS,
        http.library, error, 0, wide, 512, NULL);
    while (size > 0 && wide[size - 1] <= ' ') size--;
    char *text = size ? from_wide(wide, (int) size) : NULL, number[40];
    snprintf(number, sizeof number, "error %lu of Windows", (unsigned long) error);
    add_text(&a->parts[3], text ? text : number);
    free(text);
}

/* ----- addresses ----- */

typedef struct Address {
    bool is_safe;
    i32 port;
    WCHAR *host, *path; /* the path has the question, too */
    Bytes login;        /* `name:password`, if the address has one */
} Address;

static void free_address(Address *a) {
    free(a->host), free(a->path), free(a->login.data);
    *a = (Address) {0};
}

static int hex_digit(char c) { return c >= '0' && c <= '9' ? c - '0' : (c | 32) >= 'a' && (c | 32) <= 'f' ? (c | 32) - 'a' + 10 : -1; }

/* Returns 0, or what is wrong. */
static i32 read_address(Address *a, const char *url) {
    *a = (Address) {0};
    const char *start = strstr(url, "://");
    if (!start || strcspn(url, "/?#") < (size_t) (start - url)) return BAD_ADDRESS;
    size_t scheme = (size_t) (start - url);
    a->is_safe = scheme == 5 && !_strnicmp(url, "https", 5);
    if (!a->is_safe && !(scheme == 4 && !_strnicmp(url, "http", 4))) return NOT_ON_THE_WEB;
    start += 3;
    const char *path = start + strcspn(start, "/?#"), *host = start;
    for (const char *p = start; p < path; p++) if (*p == '@') host = p + 1;
    for (const char *p = start; p + 1 < host; p++) {
        bool is_code = *p == '%' && p + 3 < host && hex_digit(p[1]) >= 0 && hex_digit(p[2]) >= 0;
        char c = is_code ? (char) (hex_digit(p[1]) * 16 + hex_digit(p[2])) : *p;
        if (!add_bytes(&a->login, &c, 1)) return NO_MEMORY;
        if (is_code) p += 2;
    }
    if (a->login.size && !memchr(a->login.data, ':', a->login.size)) add_bytes(&a->login, ":", 1);

    const char *end = path, *bracket = *host == '[' ? memchr(host, ']', (size_t) (path - host)) : host;
    if (!bracket) return BAD_ADDRESS;
    a->port = a->is_safe ? 443 : 80;
    const char *colon = memchr(bracket, ':', (size_t) (path - bracket));
    if (colon) {
        end = colon;
        long port = 0;
        for (const char *p = colon + 1; p < path; p++) {
            if (*p < '0' || *p > '9' || (port = port * 10 + *p - '0') > 65535) return BAD_ADDRESS;
        }
        if (colon + 1 < path) a->port = (i32) port;
    }
    if (end == host || memchr(host, ' ', (size_t) (end - host))) return BAD_ADDRESS;

    /* What is no plain letter is sent as `%C3`. The part after `#` is not for the server. */
    Bytes sent = {0};
    bool is_good = *path == '/' || add_text(&sent, "/");
    for (const char *p = path; is_good && *p && *p != '#'; p++) {
        char code[4];
        if (*p == ' ') {
            free(sent.data);
            return BAD_ADDRESS;
        }
        if ((unsigned char) *p < 0x7F) is_good = add_bytes(&sent, p, 1);
        else snprintf(code, sizeof code, "%%%02X", (unsigned char) *p), is_good = add_text(&sent, code);
    }
    a->host = to_wide(host, (int) (end - host));
    a->path = is_good ? to_wide(sent.data, (int) sent.size) : NULL;
    free(sent.data);
    return a->host && a->path ? 0 : NO_MEMORY;
}

/* ----- requests ----- */

/* The line ends with 0. */
static bool add_header(HINTERNET request, char *line, size_t size) {
    bool is_empty = size && line[size - 1] == ':'; /* to replace it by nothing would take it away */
    DWORD how = WINHTTP_ADDREQ_FLAG_ADD | (is_empty ? 0 : WINHTTP_ADDREQ_FLAG_REPLACE);
    /* The usual function does not send an `ö` as it is. */
    bool is_plain = true;
    for (size_t i = 0; i < size; i++) is_plain &= (unsigned char) line[i] < 0x80;
    char *colon = strchr(line, ':');
    if (!is_plain && colon && http.WinHttpAddRequestHeadersEx) {
        *colon = 0;
        const char *header[2] = {line, colon + 1 + strspn(colon + 1, " ")};
        DWORD error = http.WinHttpAddRequestHeadersEx(request, how, 0, 0, 1, header);
        *colon = ':';
        if (!error) return true;
    }
    WCHAR *wide = to_wide(line, (int) size);
    bool is_good = wide && http.WinHttpAddRequestHeaders(request, wide, (DWORD) -1, how);
    free(wide);
    return is_good;
}

/* An empty one ends with `;`, see Web.request. */
static bool is_header(const char *line, const char *name) {
    size_t size = strlen(name);
    return !_strnicmp(line, name, size) && (line[size] == ':' || line[size] == ';');
}

/* `is_elsewhere`: another server sent us here. It is not to know what was meant for that one. */
static bool add_headers(HINTERNET request, const char *lines, const Bytes *login, bool is_elsewhere) {
    bool has_login = false;
    for (const char *line = lines, *end; (end = strchr(line, '\n')); line = end + 1) {
        bool is_login = is_header(line, "Authorization");
        if (is_elsewhere && (is_login || is_header(line, "Cookie"))) continue;
        has_login |= is_login;
        /* WinHTTP sends the body at once, and says itself how long it is. */
        if (is_header(line, "Transfer-Encoding") || is_header(line, "Content-Length") || is_header(line, "Expect")) continue;
        size_t size = (size_t) (end - line);
        char *copy = malloc(size + 1);
        if (!copy) return false;
        memcpy(copy, line, size);
        copy[size] = 0;
        if (size && copy[size - 1] == ';' && !memchr(copy, ':', size)) copy[size - 1] = ':';
        bool is_good = add_header(request, copy, size);
        free(copy);
        if (!is_good) return false;
    }
    if (has_login || !login->size) return true;
    static const char digits[] = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    Bytes line = {0};
    add_text(&line, "Authorization: Basic ");
    for (size_t i = 0; i < login->size; i += 3) {
        size_t left = login->size - i;
        const unsigned char *b = (const unsigned char *) login->data + i;
        u32 bits = (u32) b[0] << 16 | (left > 1 ? (u32) b[1] << 8 : 0) | (left > 2 ? b[2] : 0);
        char four[4] = {digits[bits >> 18], digits[bits >> 12 & 63], left > 1 ? digits[bits >> 6 & 63] : '=', left > 2 ? digits[bits & 63] : '='};
        if (!add_bytes(&line, four, 4)) break;
    }
    bool is_good = add_header(request, line.data, line.size);
    free(line.data);
    return is_good;
}

/* Returns a header of the answer for `free`, or NULL. */
static WCHAR *answer_header(HINTERNET request, DWORD which) {
    DWORD size = 0;
    http.WinHttpQueryHeaders(request, which, WINHTTP_HEADER_NAME_BY_INDEX, NULL, &size, WINHTTP_NO_HEADER_INDEX);
    if (GetLastError() != ERROR_INSUFFICIENT_BUFFER) return NULL;
    WCHAR *text = calloc(1, size + sizeof *text);
    if (text && http.WinHttpQueryHeaders(request, which, WINHTTP_HEADER_NAME_BY_INDEX, text, &size, WINHTTP_NO_HEADER_INDEX)) return text;
    free(text);
    return NULL;
}

/* Sends a request and reads the answer, or returns an error of Windows. `next` becomes the address where
 * the server sends us, if it does. */
static DWORD exchange(Answer *a, Call *c, HINTERNET request, const void *body, bool has_no_body, WCHAR **next) {
    DWORD size = body ? (DWORD) EER_LENGTH(body) : 0, error;
    BOOL has_begun = http.WinHttpSendRequest(request, WINHTTP_NO_ADDITIONAL_HEADERS, 0,
        size ? (void *) EER_DATA(body) : WINHTTP_NO_REQUEST_DATA, size, size, (DWORD_PTR) c);
    if ((error = wait_for(c, has_begun))) return error;
    if ((error = wait_for(c, http.WinHttpReceiveResponse(request, NULL)))) return error;

    DWORD status = 0, room = sizeof status;
    if (!http.WinHttpQueryHeaders(request, WINHTTP_QUERY_STATUS_CODE | WINHTTP_QUERY_FLAG_NUMBER,
        WINHTTP_HEADER_NAME_BY_INDEX, &status, &room, WINHTTP_NO_HEADER_INDEX)) return GetLastError();
    a->status = (i32) status;
    WCHAR *wide = answer_header(request, WINHTTP_QUERY_RAW_HEADERS_CRLF);
    char *headers = wide ? from_wide(wide, -1) : NULL;
    a->parts[1].size = a->parts[0].size = 0;
    if (headers) add_text(&a->parts[1], headers);
    free(wide), free(headers);
    if (status == 301 || status == 302 || status == 303 || status == 307 || status == 308) {
        *next = answer_header(request, WINHTTP_QUERY_LOCATION);
    }

    char *part = malloc(1 << 16);
    if (!part) return ERROR_NOT_ENOUGH_MEMORY;
    while (!(error = wait_for(c, http.WinHttpReadData(request, part, 1 << 16, NULL))) && c->count) {
        if (!add_bytes(&a->parts[0], part, c->count)) {
            a->error = TOO_LARGE;
            break;
        }
    }
    /* Not every version notices that a part is missing. The length of a packed answer is another one. */
    WCHAR *length = answer_header(request, WINHTTP_QUERY_CONTENT_LENGTH), *packing = answer_header(request, WINHTTP_QUERY_CONTENT_ENCODING);
    bool is_head = has_no_body || status == 204 || status == 304;
    if (!error && !a->error && length && !packing && !is_head && a->parts[0].size < _wcstoui64(length, NULL, 10)) error = ERROR_WINHTTP_CONNECTION_ERROR;
    free(length), free(packing);
    /* After a timeout, Windows may still write to `part`, so the caller has to end the request first. */
    a->reading = part;
    return error;
}

static void run_request(Answer *a, const char *url, const char *method, const char *headers, const void *body, i32 timeout) {
    static INIT_ONCE once = INIT_ONCE_STATIC_INIT;
    InitOnceExecuteOnce(&once, load_http, NULL, NULL);
    if (!http.session) {
        a->error = -1;
        return;
    }
    Call c = {.end = GetTickCount64() + (ULONGLONG) timeout};
    c.done = CreateEventW(NULL, FALSE, FALSE, NULL);
    c.closed = CreateEventW(NULL, FALSE, FALSE, NULL);
    Bytes now = {0}; /* the address, which is text that ends with 0 */
    if (*url && !strstr(url, "://")) add_text(&now, "http://");
    if (!c.done || !c.closed || !add_bytes(&now, url, strlen(url) + 1)) a->error = NO_MEMORY;
    Address first = {0}, address = {0};
    for (int turn = 0, tries = 0; !a->error; turn++) {
        free_address(&address);
        if ((a->error = read_address(&address, now.data))) break;
        if (!first.host) read_address(&first, now.data);
        bool is_elsewhere = address.is_safe != first.is_safe || address.port != first.port || !first.host || _wcsicmp(address.host, first.host);
        WCHAR *verb = to_wide(method, -1), *next = NULL;
        HINTERNET server = http.WinHttpConnect(http.session, address.host, (INTERNET_PORT) address.port, 0);
        HINTERNET request = !server || !verb ? NULL : http.WinHttpOpenRequest(server, verb, address.path, NULL,
            WINHTTP_NO_REFERER, WINHTTP_DEFAULT_ACCEPT_TYPES,
            WINHTTP_FLAG_ESCAPE_DISABLE | WINHTTP_FLAG_ESCAPE_DISABLE_QUERY | (address.is_safe ? WINHTTP_FLAG_SECURE : 0));
        DWORD error = request ? 0 : GetLastError();
        if (request) {
            Call *context = &c;
            DWORD packed = WINHTTP_DECOMPRESSION_FLAG_ALL, forever = (DWORD) -1;
            /* Passwords of the user are not for any server that asks, and cookies would tell requests apart. */
            DWORD without = WINHTTP_DISABLE_REDIRECTS | WINHTTP_DISABLE_COOKIES | WINHTTP_DISABLE_AUTHENTICATION;
            http.WinHttpSetOption(request, WINHTTP_OPTION_DISABLE_FEATURE, &without, sizeof without);
            http.WinHttpSetOption(request, WINHTTP_OPTION_DECOMPRESSION, &packed, sizeof packed);
            http.WinHttpSetOption(request, WINHTTP_OPTION_RECEIVE_RESPONSE_TIMEOUT, &forever, sizeof forever);
            http.WinHttpSetTimeouts(request, 0, 0, 0, 0); /* `wait_for` looks at the clock */
            if (!add_headers(request, headers, &address.login, is_elsewhere)) error = GetLastError();
            else if (!http.WinHttpSetOption(request, WINHTTP_OPTION_CONTEXT_VALUE, &context, sizeof context)
                || http.WinHttpSetStatusCallback(request, on_event, WINHTTP_CALLBACK_FLAG_ALL_COMPLETIONS
                    | WINHTTP_CALLBACK_FLAG_SECURE_FAILURE | WINHTTP_CALLBACK_FLAG_CONNECT_TO_SERVER | WINHTTP_CALLBACK_FLAG_HANDLES, 0) == WINHTTP_INVALID_STATUS_CALLBACK) error = GetLastError();
            else {
                error = exchange(a, &c, request, body, !strcmp(method, "HEAD"), &next);
                http.WinHttpCloseHandle(request);
                WaitForSingleObject(c.closed, INFINITE);
                request = NULL;
                free(a->reading);
                a->reading = NULL;
            }
            if (request) http.WinHttpCloseHandle(request);
        }
        if (server) http.WinHttpCloseHandle(server);
        free(verb);
        /* The server may have closed a connection that was kept for later. Then it has not seen the request. */
        bool was_closed = (error == ERROR_WINHTTP_CONNECTION_ERROR || error == ERROR_WINHTTP_INVALID_SERVER_RESPONSE) && !c.is_new && !c.has_answer;
        c.is_new = c.has_answer = false;
        if (was_closed && tries++ < 1000) turn--;
        else if (error) fail(a, error, c.unsafe);
        else if (next && !a->error) {
            if (turn == MOST_REDIRECTS) a->error = IN_A_CIRCLE;
            WCHAR *from = to_wide(now.data, -1), *to = malloc(65536 * sizeof *to);
            DWORD size = 65536;
            char *text = from && to && !http.UrlCombineW(from, next, to, &size, 0) ? from_wide(to, -1) : NULL;
            now.size = 0;
            if (!text || !add_bytes(&now, text, strlen(text) + 1)) a->error = BAD_ADDRESS;
            free(from), free(to), free(text);
            bool is_read = !strcmp(method, "GET") || !strcmp(method, "HEAD");
            if (a->status == 303 && !is_read || a->status < 303 && !strcmp(method, "POST")) {
                method = "GET";
                body = NULL;
            }
        } else {
            free(next);
            break;
        }
        free(next);
    }
    const char *server = now.data ? strstr(now.data, "://") : NULL;
    if (server) {
        /* Without the password, because programs print it. */
        size_t size = strcspn(server += 3, "/?#");
        add_bytes(&a->parts[2], now.data, (size_t) (server - now.data));
        for (const char *p = server; size && (p = memchr(server, '@', size));) size -= (size_t) (p + 1 - server), server = p + 1;
        add_text(&a->parts[2], server);
        if (!server[size]) add_text(&a->parts[2], "/");
    }
    free_address(&first), free_address(&address);
    free(now.data);
    if (c.done) CloseHandle(c.done);
    if (c.closed) CloseHandle(c.closed);
}
