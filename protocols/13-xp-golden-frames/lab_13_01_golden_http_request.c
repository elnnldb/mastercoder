/*
 * Lab 13-01 — Golden HTTP request vector
 *
 * WHY: Table-driven goldens catch parse regressions.
 *
 * WORKED EXAMPLE: fixed request parses to GET /golden.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdio.h>
#include <string.h>

static const char *GOLDEN =
    "GET /golden HTTP/1.1\r\n"
    "Host: example.test\r\n"
    "\r\n";

static int method_is_get(const char *req) {
    return strncmp(req, "GET ", 4) == 0;
}

static int path_is(const char *req, const char *path) {
    const char *p = req + 4;
    size_t n = strlen(path);
    return strncmp(p, path, n) == 0 && p[n] == ' ';
}

int main(void) {
    assert(method_is_get(GOLDEN));
    assert(path_is(GOLDEN, "/golden"));
    assert(strstr(GOLDEN, "\r\n\r\n") != NULL);
    puts("13-01 OK");
    return 0;
}
