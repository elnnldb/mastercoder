/*
 * Lab 05-01 — nonblocking read loop
 *
 * WHY: O_NONBLOCK turns "no data" into EAGAIN instead of sleeping. Event loops
 * rely on this. Busy-spinning without poll wastes CPU — next lab covers readiness.
 *
 * WORKED EXAMPLE: write to pipe; set read end nonblock; drain with EAGAIN stop.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <errno.h>
#include <fcntl.h>
#include <stdio.h>
#include <string.h>
#include <unistd.h>

static int set_nonblock(int fd) {
    int flags = fcntl(fd, F_GETFL, 0);
    if (flags < 0) return -1;
    return fcntl(fd, F_SETFL, flags | O_NONBLOCK);
}

/* Drain fd into buf until EAGAIN/EWOULDBLOCK or EOF. Returns bytes read. */
ssize_t drain_nonblock(int fd, char *buf, size_t buflen) {
    size_t n = 0;
    for (;;) {
        if (n >= buflen) break;
        ssize_t r = read(fd, buf + n, buflen - n);
        if (r < 0) {
            if (errno == EAGAIN || errno == EWOULDBLOCK) break;
            return -1;
        }
        if (r == 0) break; /* EOF */
        n += (size_t)r;
    }
    return (ssize_t)n;
}

int main(void) {
    int fds[2];
    assert(pipe(fds) == 0);
    assert(set_nonblock(fds[0]) == 0);
    assert(write(fds[1], "abc", 3) == 3);
    char buf[16];
    ssize_t n = drain_nonblock(fds[0], buf, sizeof buf);
    assert(n == 3);
    assert(memcmp(buf, "abc", 3) == 0);
    /* empty now → EAGAIN path returns 0 bytes */
    n = drain_nonblock(fds[0], buf, sizeof buf);
    assert(n == 0);
    close(fds[0]);
    close(fds[1]);
    puts("05-01 OK");
    return 0;
}
