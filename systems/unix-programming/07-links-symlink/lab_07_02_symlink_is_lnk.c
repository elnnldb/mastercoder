/*
 * Lab 07-02 — symlink / readlink / loop detect
 *
 * WHY: S_ISLNK via lstat; readlink recovers the target. Bounded walks reject
 * cycles and oversize targets.
 *
 * FAILURE MODES:
 *   - symlink_loop: A→B→A
 *   - target_oversize: readlink buffer too small / reject long targets
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <errno.h>
#include <fcntl.h>
#include <stdio.h>
#include <string.h>
#include <sys/stat.h>
#include <unistd.h>

enum { MAX_LINK_WALK = 8, MAX_TARGET = 64 };

static int is_lnk(const char *path) {
    struct stat st;
    if (lstat(path, &st) != 0)
        return -1;
    return S_ISLNK(st.st_mode) ? 1 : 0;
}

static int read_target(const char *path, char *buf, size_t buflen) {
    if (buflen < 2)
        return -1;
    ssize_t n = readlink(path, buf, buflen - 1);
    if (n < 0)
        return -1;
    if ((size_t)n >= buflen - 1 && n == (ssize_t)(buflen - 1)) {
        /* May be truncated — treat as oversize for this lab. */
        errno = ENAMETOOLONG;
        return -1; /* FAILURE: target_oversize */
    }
    buf[n] = '\0';
    if ((size_t)n > MAX_TARGET) {
        errno = ENAMETOOLONG;
        return -1;
    }
    return 0;
}

/* Follow symlink chain with a hop cap; returns 0 on resolve, -1 on loop/error. */
static int resolve_bounded(const char *start, char *out, size_t out_sz) {
    char cur[256];
    if (strlen(start) >= sizeof cur)
        return -1;
    memcpy(cur, start, strlen(start) + 1);

    for (int hop = 0; hop < MAX_LINK_WALK; hop++) {
        int ln = is_lnk(cur);
        if (ln < 0)
            return -1;
        if (ln == 0) {
            if (strlen(cur) >= out_sz)
                return -1;
            memcpy(out, cur, strlen(cur) + 1);
            return 0;
        }
        char tgt[256];
        if (read_target(cur, tgt, sizeof tgt) != 0)
            return -1;
        /* Relative targets: for this lab we only create absolute-style names in /tmp */
        if (strlen(tgt) >= sizeof cur)
            return -1;
        memcpy(cur, tgt, strlen(tgt) + 1);
    }
    errno = ELOOP;
    return -1; /* FAILURE: symlink_loop */
}

int main(void) {
    char a[64], b[64], target[64];
    memcpy(target, "/tmp/mc_unix_07t_XXXXXX", 24);
    int fd = mkstemp(target);
    assert(fd >= 0);
    assert(write(fd, "T", 1) == 1);
    close(fd);

    snprintf(a, sizeof a, "%s.sym", target);
    unlink(a);
    assert(symlink(target, a) == 0);
    assert(is_lnk(a) == 1);
    assert(is_lnk(target) == 0);

    char buf[128];
    assert(read_target(a, buf, sizeof buf) == 0);
    assert(strcmp(buf, target) == 0);

    char resolved[128];
    assert(resolve_bounded(a, resolved, sizeof resolved) == 0);
    assert(strcmp(resolved, target) == 0);

    /* Loop: a2 → b2 → a2 */
    snprintf(a, sizeof a, "%s.a2", target);
    snprintf(b, sizeof b, "%s.b2", target);
    unlink(a);
    unlink(b);
    assert(symlink(b, a) == 0);
    assert(symlink(a, b) == 0);
    errno = 0;
    assert(resolve_bounded(a, resolved, sizeof resolved) == -1);
    assert(errno == ELOOP);

    unlink(a);
    unlink(b);
    unlink(target);
    snprintf(a, sizeof a, "%s.sym", target);
    unlink(a);
    puts("07-02 OK");
    return 0;
}
