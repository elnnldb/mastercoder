/*
 * Lab 14-02 — Need-more-data status
 *
 * WHY: Parsers return WANT_MORE vs OK vs ERR — never assume complete.
 *
 * WORKED EXAMPLE: incomplete HTTP request line → WANT_MORE.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdio.h>
#include <string.h>

typedef enum { PARSE_OK, PARSE_WANT_MORE, PARSE_ERR } parse_t;

static parse_t parse_req_line(const char *buf, size_t n) {
    if (n > 1024) return PARSE_ERR;
    /* look for CRLF within buffer */
    for (size_t i = 0; i + 1 < n; i++) {
        if (buf[i] == '\r' && buf[i + 1] == '\n') {
            if (i < 3) return PARSE_ERR;
            return PARSE_OK;
        }
    }
    return PARSE_WANT_MORE;
}

int main(void) {
    const char *partial = "GET /x HTTP/1.1\r";
    assert(parse_req_line(partial, strlen(partial)) == PARSE_WANT_MORE);
    const char *full = "GET /x HTTP/1.1\r\n";
    assert(parse_req_line(full, strlen(full)) == PARSE_OK);
    assert(parse_req_line("\r\n", 2) == PARSE_ERR);
    puts("14-02 OK");
    return 0;
}
