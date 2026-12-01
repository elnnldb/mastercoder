/*
 * Lab 15-01 — path jail resolve
 *
 * WHY: TOCTOU and `../` escapes bypass naive open(). Jail a user path under a
 * root by rejecting absolute escapes and `..` components (teaching sketch —
 * production often uses openat + O_NOFOLLOW + directory FDs).
 *
 * WORKED EXAMPLE: root=/var/app; "docs/a.txt" OK; "../etc/passwd" rejected.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdio.h>
#include <string.h>

/* Join root + rel into out. Reject if rel is absolute or contains ".." segment.
 * Returns 0 on success. */
int jail_join(const char *root, const char *rel, char *out, size_t outlen) {
    if (!root || !rel || !out || outlen == 0) return -1;
    if (rel[0] == '/') return -1;
    /* scan segments */
    const char *p = rel;
    while (*p) {
        if (p[0] == '.' && p[1] == '.' && (p[2] == '/' || p[2] == '\0')) return -1;
        if (p[0] == '.' && p[1] == '.' && p[2] == '\\') return -1;
        /* advance to next segment */
        const char *slash = strchr(p, '/');
        if (!slash) break;
        p = slash + 1;
    }
    /* also reject prefix ".." alone already handled; reject empty */
    if (rel[0] == '\0') return -1;
    int n = snprintf(out, outlen, "%s/%s", root, rel);
    if (n < 0 || (size_t)n >= outlen) return -1;
    /* final check: out must start with root + '/' */
    size_t rlen = strlen(root);
    if (strncmp(out, root, rlen) != 0) return -1;
    if (out[rlen] != '/') return -1;
    return 0;
}

int main(void) {
    char out[256];
    assert(jail_join("/var/app", "docs/a.txt", out, sizeof out) == 0);
    assert(strcmp(out, "/var/app/docs/a.txt") == 0);
    assert(jail_join("/var/app", "../etc/passwd", out, sizeof out) != 0);
    assert(jail_join("/var/app", "/etc/passwd", out, sizeof out) != 0);
    assert(jail_join("/var/app", "ok/../secret", out, sizeof out) != 0);
    puts("15-01 OK");
    return 0;
}
