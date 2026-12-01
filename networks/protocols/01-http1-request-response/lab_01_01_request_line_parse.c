/*
 * Lab 01-01 — HTTP/1.1 request line parse
 *
 * WHY: METHOD SP path SP HTTP/x.y CRLF — first line gates everything else.
 *
 * WORKED EXAMPLE: GET /x HTTP/1.1
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdio.h>
#include <string.h>

typedef struct {
    char method[8];
    char path[64];
    char version[16];
} req_line_t;

static int parse_request_line(const char *s, req_line_t *o) {
    const char *sp1 = strchr(s, ' ');
    if (!sp1) return -1;
    const char *sp2 = strchr(sp1 + 1, ' ');
    if (!sp2) return -1;
    const char *crlf = strstr(sp2 + 1, "\r\n");
    if (!crlf) return -1;

    size_t mlen = (size_t)(sp1 - s);
    size_t plen = (size_t)(sp2 - (sp1 + 1));
    size_t vlen = (size_t)(crlf - (sp2 + 1));
    if (mlen == 0 || mlen >= sizeof o->method) return -1;
    if (plen == 0 || plen >= sizeof o->path) return -1;
    if (vlen == 0 || vlen >= sizeof o->version) return -1;

    memcpy(o->method, s, mlen); o->method[mlen] = 0;
    memcpy(o->path, sp1 + 1, plen); o->path[plen] = 0;
    memcpy(o->version, sp2 + 1, vlen); o->version[vlen] = 0;
    return 0;
}

int main(void) {
    req_line_t r;
    assert(parse_request_line("GET /x HTTP/1.1\r\nHost: a\r\n", &r) == 0);
    assert(strcmp(r.method, "GET") == 0);
    assert(strcmp(r.path, "/x") == 0);
    assert(strcmp(r.version, "HTTP/1.1") == 0);
    assert(parse_request_line("GET /x HTTP/1.1", &r) < 0);
    puts("01-01 OK");
    return 0;
}
