/*
 * Lab 17-02 — Landlock-like path prefix allow
 * WHY: Confine filesystem view even if open() is permitted.
 * WORKED EXAMPLE: allow /app/data; deny /etc/passwd.
 * HARD MODE: Wipe; handle .. normalization.
 */
#include <assert.h>
#include <stdio.h>
#include <string.h>

static int path_allowed(const char *path, const char *prefix) {
    size_t n = strlen(prefix);
    if (strncmp(path, prefix, n) != 0) return 0;
    if (path[n] == '\0' || path[n] == '/') return 1;
    return 0;
}

int main(void) {
    assert(path_allowed("/app/data/x", "/app/data"));
    assert(path_allowed("/app/data", "/app/data"));
    assert(!path_allowed("/app/datax", "/app/data"));
    assert(!path_allowed("/etc/passwd", "/app/data"));
    puts("17-02 OK");
    return 0;
}
