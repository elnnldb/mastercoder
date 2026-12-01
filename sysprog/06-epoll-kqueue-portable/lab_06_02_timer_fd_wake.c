/*
 * Lab 06-02 — timer + FD wake via portable wait
 *
 * WHY: Reactors need timeouts (heartbeats, idle kills) as first-class events.
 * On kqueue use EVFILT_TIMER; on poll use poll timeout + clock check.
 *
 * WORKED EXAMPLE: 50ms timer fires with no FD activity.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdio.h>
#include <string.h>
#include <unistd.h>
#include <time.h>

#if defined(__APPLE__) || defined(__FreeBSD__) || defined(__OpenBSD__) || defined(__NetBSD__)
#define SYSPROG_HAS_KQUEUE 1
#include <sys/event.h>
#include <sys/time.h>
#else
#define SYSPROG_HAS_KQUEUE 0
#include <poll.h>
#endif

enum { EV_NONE = 0, EV_TIMER = 1, EV_FD = 2 };

#if SYSPROG_HAS_KQUEUE
int wait_timer_or_fd(int fd, int timeout_ms) {
    int kq = kqueue();
    assert(kq >= 0);
    struct kevent ch[2];
    int nch = 0;
    if (fd >= 0) {
        EV_SET(&ch[nch++], fd, EVFILT_READ, EV_ADD | EV_ENABLE, 0, 0, NULL);
    }
    EV_SET(&ch[nch++], 1, EVFILT_TIMER, EV_ADD | EV_ENABLE, 0, timeout_ms, NULL);
    struct kevent ev;
    int n = kevent(kq, ch, nch, &ev, 1, NULL);
    close(kq);
    if (n <= 0) return EV_NONE;
    if (ev.filter == EVFILT_TIMER) return EV_TIMER;
    return EV_FD;
}
#else
int wait_timer_or_fd(int fd, int timeout_ms) {
    if (fd < 0) {
        usleep((useconds_t)timeout_ms * 1000u);
        return EV_TIMER;
    }
    struct pollfd pfd = {.fd = fd, .events = POLLIN};
    int r = poll(&pfd, 1, timeout_ms);
    if (r == 0) return EV_TIMER;
    if (r > 0 && (pfd.revents & POLLIN)) return EV_FD;
    return EV_NONE;
}
#endif

int main(void) {
    int kind = wait_timer_or_fd(-1, 50);
    assert(kind == EV_TIMER);
    int fds[2];
    assert(pipe(fds) == 0);
    assert(write(fds[1], "z", 1) == 1);
    kind = wait_timer_or_fd(fds[0], 1000);
    assert(kind == EV_FD);
    close(fds[0]);
    close(fds[1]);
    puts("06-02 OK");
    return 0;
}
