/*
 * Lab 18-01 — SIGTERM/SIGINT self-pipe (or flag)
 *
 * WHY: Handlers may only call async-signal-safe functions. Writing one byte to
 * a self-pipe is safe; the event loop then reads the pipe and shuts down cleanly.
 * A volatile sig_atomic_t flag is the minimal fallback when you cannot poll.
 *
 * WORKED EXAMPLE: kill(SIGTERM) → handler writes pipe → poll wakes → shutdown=1.
 * (Production also traps SIGINT the same way; tests use SIGTERM/SIGUSR1 so shells
 * that intercept SIGINT do not steal the signal.)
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
    /* Self-pipe: one byte wakes poll. Ignore EAGAIN if pipe is full. */
    if (g_pipe[1] >= 0) {
        char b = 1;
        (void)write(g_pipe[1], &b, 1);
    }
}

static int self_pipe_init(void) {
    if (pipe(g_pipe) != 0) {
        return -1;
    }
    /* Non-blocking write so a burst of signals cannot block the handler. */
    int flags = fcntl(g_pipe[1], F_GETFL, 0);
    if (flags < 0 || fcntl(g_pipe[1], F_SETFL, flags | O_NONBLOCK) < 0) {
        return -1;
    }
    flags = fcntl(g_pipe[0], F_GETFL, 0);
    if (flags < 0 || fcntl(g_pipe[0], F_SETFL, flags | O_NONBLOCK) < 0) {
        return -1;
    }
    return 0;
}

static void self_pipe_close(void) {
    if (g_pipe[0] >= 0) {
        close(g_pipe[0]);
        g_pipe[0] = -1;
    }
    if (g_pipe[1] >= 0) {
        close(g_pipe[1]);
        g_pipe[1] = -1;
    }
}

static void install_handlers(void) {
    struct sigaction sa;
    sa.sa_handler = on_signal;
    sigemptyset(&sa.sa_mask);
    sa.sa_flags = 0; /* no SA_RESTART — we want poll woken promptly */
    assert(sigaction(SIGTERM, &sa, NULL) == 0);
    assert(sigaction(SIGINT, &sa, NULL) == 0);
    assert(sigaction(SIGUSR1, &sa, NULL) == 0);
}

/* Wait until the self-pipe is readable or timeout_ms elapses. Returns 1 if signal. */
static int wait_for_shutdown(int timeout_ms) {
    struct pollfd pfd = {.fd = g_pipe[0], .events = POLLIN};
    int r = poll(&pfd, 1, timeout_ms);
    if (r > 0 && (pfd.revents & POLLIN)) {
        char buf[16];
        while (read(g_pipe[0], buf, sizeof buf) > 0) {
            /* drain */
        }
        return 1;
    }
    return g_flag ? 1 : 0;
}

int main(void) {
    assert(self_pipe_init() == 0);
    install_handlers();

    assert(g_flag == 0);
    assert(kill(getpid(), SIGTERM) == 0);
    assert(wait_for_shutdown(200) == 1);
    assert(g_flag == 1);

    /* Second signal still drains cleanly. */
    g_flag = 0;
    assert(kill(getpid(), SIGUSR1) == 0);
    assert(wait_for_shutdown(200) == 1);
    assert(g_flag == 1);

    /* No signal → timeout path returns 0 when flag clear. */
    g_flag = 0;
    assert(wait_for_shutdown(20) == 0);

    self_pipe_close();
    puts("18-01 OK");
    return 0;
}
