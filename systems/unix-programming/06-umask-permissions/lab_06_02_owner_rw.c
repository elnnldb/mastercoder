/*
 * Lab 06-02 — owner rw (0600) under umask
 *
 * WHY: Secrets and temp files should be owner-only. Pair requested 0600 with
 * a full umask (0077 or 077) so group/other bits cannot sneak in.
 *
 * FAILURE MODES:
 *   - world_readable: umask too weak for secret files
 *   - umask_leak: forgetting to restore
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <fcntl.h>
#include <stdio.h>
#include <string.h>
#include <sys/stat.h>
#include <unistd.h>

static int owner_rw_only(mode_t m) {
    mode_t perms = m & 0777;
    return perms == 0600;
}

static int create_secret(const char *path) {
    mode_t old = umask(0077);
    int fd = open(path, O_CREAT | O_WRONLY | O_TRUNC | O_EXCL, 0600);
    umask(old);
    if (fd < 0)
        return -1;
    const char *secret = "token-value";
    ssize_t n = write(fd, secret, strlen(secret));
    int rc = 0;
    if (n != (ssize_t)strlen(secret))
        rc = -1;
    if (close(fd) != 0)
        rc = -1;
    return rc;
}

int main(void) {
    assert(owner_rw_only(S_IFREG | 0600));
    assert(!owner_rw_only(S_IFREG | 0644));
    assert(!owner_rw_only(S_IFREG | 0666));

    char path[64];
    memcpy(path, "/tmp/mc_unix_06b_XXXXXX", 24);
    int tmp = mkstemp(path);
    assert(tmp >= 0);
    close(tmp);
    unlink(path);

    mode_t before = umask(0);
    umask(before);

    assert(create_secret(path) == 0);

    struct stat st;
    assert(stat(path, &st) == 0);
    assert(S_ISREG(st.st_mode));
    assert(owner_rw_only(st.st_mode));
    /* No group/other bits */
    assert((st.st_mode & 0077) == 0);

    mode_t after = umask(0);
    umask(after);
    assert(after == before); /* FAILURE: umask_leak if unequal */

    unlink(path);
    puts("06-02 OK");
    return 0;
}
