/*
 * Lab 01-02 — HTTP/1.1 response status + Content-Length
 *
 * WHY: Status code + length header drive body reads.
 *
 * WORKED EXAMPLE: 200 OK with Content-Length: 5 → body "hello".
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

static int parse_status_code(const char *s) {
    /* HTTP/1.1 200 OK\r\n */
    const char *sp = strchr(s, ' ');
    if (!sp) return -1;
    return atoi(sp + 1);
}

static int ci_prefix(const char *s, const char *pfx) {
    for (; *pfx; s++, pfx++) {
        char a = *s, b = *pfx;
        if (a >= 'A' && a <= 'Z') a = (char)(a - 'A' + 'a');
        if (b >= 'A' && b <= 'Z') b = (char)(b - 'A' + 'a');
        if (a != b) return 0;
    }
    return 1;
}

static int find_content_length(const char *hdrs) {
    const char *p = hdrs;
    while (*p) {
        const char *eol = strstr(p, "\r\n");
        if (!eol) return -1;
        if (eol == p) return -1; /* empty line without finding */
        if (ci_prefix(p, "content-length:")) {
            return atoi(p + 15);
        }
        p = eol + 2;
    }
    return -1;
}

int main(void) {
    const char *resp =
        "HTTP/1.1 200 OK\r\n"
        "Content-Length: 5\r\n"
        "\r\n"
        "hello";
    assert(parse_status_code(resp) == 200);
    assert(find_content_length(resp) == 5);
    const char *body = strstr(resp, "\r\n\r\n");
    assert(body && memcmp(body + 4, "hello", 5) == 0);
    puts("01-02 OK");
    return 0;
}
