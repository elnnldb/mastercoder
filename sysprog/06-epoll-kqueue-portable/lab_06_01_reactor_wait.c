/*
 * Lab 06-01 — portable reactor register/wait
 *
 * WHY: Linux epoll is not on macOS. A tiny reactor that uses kqueue on Darwin
 * and poll elsewhere keeps libraries portable.
 *
 * WORKED EXAMPLE: register pipe read end; write wakes wait.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <errno.h>
#include <poll.h>
#include <stdio.h>
#include <string.h>
#include <unistd.h>

#if defined(__APPLE__) || defined(__FreeBSD__) || defined(__OpenBSD__) || defined(__NetBSD__)
#define SYSPROG_HAS_KQUEUE 1
#include <sys/event.h>
#include <sys/time.h>
#else
#define SYSPROG_HAS_KQUEUE 0
#endif

typedef struct {
    int backend_fd; /* kqueue fd or -1 for poll mode */
    int fds[8];
    int nfds;
} reactor_t;

int reactor_init(reactor_t *r) {
    memset(r, 0, sizeof *r);
    r->backend_fd = -1;
#if SYSPROG_HAS_KQUEUE
    r->backend_fd = kqueue();
    if (r->backend_fd < 0) return -1;
#endif
    return 0;
}

void reactor_close(reactor_t *r) {
    if (r->backend_fd >= 0) close(r->backend_fd);
    r->backend_fd = -1;
    r->nfds = 0;
}

int reactor_add_fd(reactor_t *r, int fd) {
    if (r->nfds >= 8) return -1;
#if SYSPROG_HAS_KQUEUE
    struct kevent ev;
    EV_SET(&ev, fd, EVFILT_READ, EV_ADD | EV_ENABLE, 0, 0, NULL);
    if (kevent(r->backend_fd, &ev, 1, NULL, 0, NULL) < 0) return -1;
#endif
    r->fds[r->nfds++] = fd;
    return 0;
}

/* Wait up to timeout_ms for any registered FD readable. Returns fd or -1. */
int reactor_wait(reactor_t *r, int timeout_ms) {
#if SYSPROG_HAS_KQUEUE
    struct kevent ev;
    struct timespec ts, *tsp = NULL;
    if (timeout_ms >= 0) {
        ts.tv_sec = timeout_ms / 1000;
        ts.tv_nsec = (long)(timeout_ms % 1000) * 1000000L;
        tsp = &ts;
    }
    int n = kevent(r->backend_fd, NULL, 0, &ev, 1, tsp);
    if (n < 0) return -1;
    if (n == 0) return -1;
    return (int)ev.ident;
#else
    struct pollfd pfds[8];
    for (int i = 0; i < r->nfds; i++) {
        pfds[i].fd = r->fds[i];
        pfds[i].events = POLLIN;
        pfds[i].revents = 0;
    }
    int n = poll(pfds, (nfds_t)r->nfds, timeout_ms);
    if (n <= 0) return -1;
    for (int i = 0; i < r->nfds; i++) {
        if (pfds[i].revents & POLLIN) return pfds[i].fd;
    }
    return -1;
#endif
}

int main(void) {
    int fds[2];
    assert(pipe(fds) == 0);
    reactor_t r;
    assert(reactor_init(&r) == 0);
    assert(reactor_add_fd(&r, fds[0]) == 0);
    assert(write(fds[1], "x", 1) == 1);
    int ready = reactor_wait(&r, 1000);
    assert(ready == fds[0]);
    char b;
    assert(read(fds[0], &b, 1) == 1);
    reactor_close(&r);
    close(fds[0]);
    close(fds[1]);
    puts("06-01 OK");
    return 0;
}
