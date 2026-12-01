/*
 * Lab 11-01 — read_full / write_full
 *
 * WHY: read/write may transfer fewer bytes than requested. Network and pipe
 * code that ignores short I/O corrupts protocols.
 *
 * WORKED EXAMPLE: write_full across a pipe; read_full reassembles the message.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <errno.h>
#include <stdio.h>
#include <string.h>
#include <unistd.h>

ssize_t write_full(int fd, const void *buf, size_t len) {
    const char *p = buf;
    size_t left = len;
    while (left > 0) {
        ssize_t n = write(fd, p, left);
        if (n < 0) {
            if (errno == EINTR) continue;
            return -1;
        }
        if (n == 0) return -1; /* should not happen on pipes */
        p += n;
        left -= (size_t)n;
    }
    return (ssize_t)len;
}

ssize_t read_full(int fd, void *buf, size_t len) {
    char *p = buf;
    size_t left = len;
    while (left > 0) {
        ssize_t n = read(fd, p, left);
        if (n < 0) {
            if (errno == EINTR) continue;
            return -1;
        }
        if (n == 0) return (ssize_t)(len - left); /* EOF */
        p += n;
        left -= (size_t)n;
    }
    return (ssize_t)len;
}

int main(void) {
    int fds[2];
    assert(pipe(fds) == 0);
    const char *msg = "partial-io-message";
    size_t len = strlen(msg);
    assert(write_full(fds[1], msg, len) == (ssize_t)len);
    close(fds[1]);
    char buf[64];
    assert(read_full(fds[0], buf, len) == (ssize_t)len);
    buf[len] = '\0';
    assert(strcmp(buf, msg) == 0);
    close(fds[0]);
    puts("11-01 OK");
    return 0;
}
