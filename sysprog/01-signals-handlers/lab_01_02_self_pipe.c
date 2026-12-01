/*
 * Lab 01-02 — self-pipe / flag shutdown
 *
 * WHY: Handlers may only call async-signal-safe functions. Writing one byte to
 * a self-pipe wakes poll; a sig_atomic_t flag is the minimal alternative.
 *
 * WORKED EXAMPLE: SIGUSR1 → write pipe → poll wakes → shutdown observed.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <errno.h>
#include <fcntl.h>
#include <poll.h>
#include <signal.h>
#include <stdio.h>
#include <unistd.h>

static int g_pipe[2] = {-1, -1};
static volatile sig_atomic_t g_flag = 0;

static void on_signal(int sig) {
    (void)sig;
    g_flag = 1;
    if (g_pipe[1] >= 0) {
        char b = 1;
        (void)write(g_pipe[1], &b, 1);
    }
}

static int self_pipe_init(void) {
    if (pipe(g_pipe) != 0) return -1;
    for (int i = 0; i < 2; i++) {
        int flags = fcntl(g_pipe[i], F_GETFL, 0);
        if (flags < 0 || fcntl(g_pipe[i], F_SETFL, flags | O_NONBLOCK) < 0) return -1;
    }
    return 0;
}

static int wait_for_signal(int timeout_ms) {
    struct pollfd pfd = {.fd = g_pipe[0], .events = POLLIN};
    int r = poll(&pfd, 1, timeout_ms);
    if (r > 0 && (pfd.revents & POLLIN)) {
        char buf[16];
        while (read(g_pipe[0], buf, sizeof buf) > 0) {}
        return 1;
    }
    return g_flag ? 1 : 0;
}

int main(void) {
    assert(self_pipe_init() == 0);
    struct sigaction sa;
    sa.sa_handler = on_signal;
    sigemptyset(&sa.sa_mask);
    sa.sa_flags = 0;
    assert(sigaction(SIGUSR1, &sa, NULL) == 0);
    raise(SIGUSR1);
    assert(wait_for_signal(500) == 1);
    assert(g_flag == 1);
    close(g_pipe[0]);
    close(g_pipe[1]);
    puts("01-02 OK");
    return 0;
}
