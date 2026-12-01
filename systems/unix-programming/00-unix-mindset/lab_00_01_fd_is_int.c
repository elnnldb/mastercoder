/*
 * Lab 00-01 — fd is int
 *
 * WHY: FDs are small non-negative ints indexing the process FD table.
 * Negative return from open/read means error; never use as an index.
 *
 * FAILURE MODES:
 *   - fd_invalid: treating -1 / errno as a live descriptor
 *   - fd_overflow_rlimit: opening until soft NOFILE is exhausted
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <errno.h>
#include <fcntl.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/resource.h>
#include <unistd.h>

static int fd_ok(int fd) {
    return fd >= 0;
}

/* Sketch: soft NOFILE is an upper bound on simultaneous open FDs. */
static int soft_nofile(rlim_t *out) {
    struct rlimit rl;
    if (getrlimit(RLIMIT_NOFILE, &rl) != 0)
        return -1;
    *out = rl.rlim_cur;
    return 0;
}

static int make_temp(char *path, size_t path_sz) {
    /* FAILURE: path_too_short */
    if (path_sz < 32)
        return -1;
    memcpy(path, "/tmp/mc_unix_00_XXXXXX", 23);
    int fd = mkstemp(path);
    return fd;
}

int main(void) {
    assert(fd_ok(STDIN_FILENO));
    assert(fd_ok(STDOUT_FILENO));
    assert(fd_ok(STDERR_FILENO));
    assert(!fd_ok(-1));
    assert(!fd_ok(-EINTR));

    rlim_t soft = 0;
    assert(soft_nofile(&soft) == 0);
    assert(soft > 3); /* at least stdio + one spare */

    char path[64];
    int fd = make_temp(path, sizeof path);
    assert(fd_ok(fd));
    /* Lowest free FD is typically >= 3 while stdio is open. */
    assert(fd >= 3);

    /* FAILURE: open_missing → errno ENOENT, fd stays invalid */
    errno = 0;
    int bad = open("/tmp/mc_unix_00_does_not_exist_xyz", O_RDONLY);
    assert(bad < 0);
    assert(errno == ENOENT);
    assert(!fd_ok(bad));

    assert(close(fd) == 0);
    unlink(path);
    puts("00-01 OK");
    return 0;
}
