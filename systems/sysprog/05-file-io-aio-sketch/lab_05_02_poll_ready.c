/*
 * Lab 05-02 — poll readiness (AIO sketch contrast)
 *
 * WHY: True kernel AIO / io_uring is Linux-specific. Portable servers use
 * nonblocking FDs + poll/kqueue. poll reports when a read won't block.
 *
 * WORKED EXAMPLE: poll blocks until writer fills pipe; then read succeeds.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <poll.h>
#include <stdio.h>
#include <string.h>
#include <sys/wait.h>
#include <unistd.h>

int poll_then_read(void) {
    int fds[2];
    assert(pipe(fds) == 0);
    pid_t pid = fork();
    assert(pid >= 0);
    if (pid == 0) {
        close(fds[0]);
        usleep(50 * 1000);
        assert(write(fds[1], "rdy", 3) == 3);
        close(fds[1]);
        _exit(0);
    }
    close(fds[1]);
    struct pollfd pfd = {.fd = fds[0], .events = POLLIN};
    int r = poll(&pfd, 1, 2000);
    assert(r == 1);
    assert(pfd.revents & POLLIN);
    char buf[8] = {0};
    assert(read(fds[0], buf, sizeof buf) == 3);
    assert(memcmp(buf, "rdy", 3) == 0);
    close(fds[0]);
    int status = 0;
    assert(waitpid(pid, &status, 0) == pid);
    return 0;
}

int main(void) {
    assert(poll_then_read() == 0);
    puts("05-02 OK");
    return 0;
}
