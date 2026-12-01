/*
 * Lab 08-01 — dup2 redirect write to file
 *
 * WHY: dup2(oldfd, newfd) makes newfd refer to the same OFD. Redirecting
 * stdout (or a custom target FD) is how shells implement `> file`.
 *
 * FAILURE MODES:
 *   - dup2_bad_old: oldfd not open → EBADF
 *   - lost_original: forgetting to save/restore stdout
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <errno.h>
#include <fcntl.h>
#include <stdio.h>
#include <string.h>
#include <unistd.h>

static ssize_t write_all(int fd, const void *buf, size_t len) {
    const char *p = buf;
    size_t left = len;
    while (left > 0) {
        ssize_t n = write(fd, p, left);
        if (n < 0) {
            if (errno == EINTR)
                continue;
            return -1;
        }
        if (n == 0)
            return -1;
        p += n;
        left -= (size_t)n;
    }
    return (ssize_t)len;
}

int main(void) {
    char path[64];
    memcpy(path, "/tmp/mc_unix_08_XXXXXX", 23);
    int file_fd = mkstemp(path);
    assert(file_fd >= 0);

    /* Use a high spare FD as redirect target (avoid clobbering real stdout). */
    const int target = 20;
    close(target); /* ensure free; ignore error */

    assert(dup2(file_fd, target) == target);

    const char *msg = "dup2-redirected-bytes\n";
    assert(write_all(target, msg, strlen(msg)) == (ssize_t)strlen(msg));

    /* Same OFD: offset visible via file_fd */
    off_t off = lseek(file_fd, 0, SEEK_CUR);
    assert(off == (off_t)strlen(msg));

    assert(lseek(file_fd, 0, SEEK_SET) == 0);
    char buf[64];
    ssize_t n = read(file_fd, buf, sizeof buf - 1);
    assert(n == (ssize_t)strlen(msg));
    buf[n] = '\0';
    assert(strcmp(buf, msg) == 0);

    /* FAILURE: dup2_bad_old */
    errno = 0;
    assert(dup2(-1, target) < 0);
    assert(errno == EBADF);

    assert(close(target) == 0);
    assert(close(file_fd) == 0);
    unlink(path);
    puts("08-01 OK");
    return 0;
}
