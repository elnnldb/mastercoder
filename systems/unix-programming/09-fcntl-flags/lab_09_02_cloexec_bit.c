/*
 * Lab 09-02 — FD_CLOEXEC via fcntl F_GETFD / F_SETFD
 *
 * WHY: Close-on-exec prevents FD leaks across exec. Prefer O_CLOEXEC at open
 * time; F_SETFD can set it later.
 *
 * FAILURE MODES:
 *   - cloexec_missing: child inherits unintended FDs
 *   - bad_fd: F_GETFD on invalid FD → EBADF
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <errno.h>
#include <fcntl.h>
#include <stdio.h>
#include <string.h>
#include <unistd.h>

static int has_cloexec(int fd) {
    int flags = fcntl(fd, F_GETFD);
    if (flags < 0)
        return -1;
    return (flags & FD_CLOEXEC) != 0;
}

static int set_cloexec(int fd, int on) {
    int flags = fcntl(fd, F_GETFD);
    if (flags < 0)
        return -1;
    if (on)
        flags |= FD_CLOEXEC;
    else
        flags &= ~FD_CLOEXEC;
    return fcntl(fd, F_SETFD, flags);
}

int main(void) {
    char path[64];
    memcpy(path, "/tmp/mc_unix_09b_XXXXXX", 24);
    int fd = mkstemp(path);
    assert(fd >= 0);

    /* mkstemp typically does not set CLOEXEC */
    int c = has_cloexec(fd);
    assert(c == 0 || c == 1); /* platform may vary; we force below */
    assert(set_cloexec(fd, 1) == 0);
    assert(has_cloexec(fd) == 1);
    assert(set_cloexec(fd, 0) == 0);
    assert(has_cloexec(fd) == 0);
    assert(set_cloexec(fd, 1) == 0);
    assert(has_cloexec(fd) == 1);

#ifdef O_CLOEXEC
    char path2[64];
    memcpy(path2, "/tmp/mc_unix_09c_XXXXXX", 24);
    /* open with O_CLOEXEC */
    int fd2 = open(path, O_RDONLY | O_CLOEXEC);
    assert(fd2 >= 0);
    assert(has_cloexec(fd2) == 1);
    assert(close(fd2) == 0);
    (void)path2;
#endif

    assert(close(fd) == 0);
    errno = 0;
    assert(has_cloexec(fd) == -1);
    assert(errno == EBADF);

    unlink(path);
    puts("09-02 OK");
    return 0;
}
