/*
 * Lab 01-01 — sigaction + signal mask
 *
 * WHY: signal() is underspecified across Unixes. sigaction gives flags + mask.
 * Blocking a signal during a critical section prevents mid-update delivery.
 *
 * WORKED EXAMPLE: block SIGUSR1, raise it (pending), unblock → handler runs once.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <signal.h>
#include <stdio.h>
#include <unistd.h>

static volatile sig_atomic_t g_got = 0;

static void on_usr1(int sig) {
    (void)sig;
    g_got = 1;
}

void install_usr1(void) {
    struct sigaction sa;
    sa.sa_handler = on_usr1;
    sigemptyset(&sa.sa_mask);
    sa.sa_flags = 0;
    assert(sigaction(SIGUSR1, &sa, NULL) == 0);
}

/* Block SIGUSR1, raise it, confirm handler has not run, then unblock. */
int blocked_raise_then_unblock(void) {
    g_got = 0;
    sigset_t set, old;
    sigemptyset(&set);
    sigaddset(&set, SIGUSR1);
    assert(sigprocmask(SIG_BLOCK, &set, &old) == 0);
    raise(SIGUSR1);
    /* Still blocked — handler must not have run yet. */
    if (g_got != 0) {
        sigprocmask(SIG_SETMASK, &old, NULL);
        return -1;
    }
    assert(sigprocmask(SIG_SETMASK, &old, NULL) == 0);
    /* Delivery may be synchronous on unblock; give a tiny yield. */
    for (int i = 0; i < 1000 && !g_got; i++) {
        /* spin briefly */
    }
    return g_got ? 0 : -1;
}

int main(void) {
    install_usr1();
    assert(blocked_raise_then_unblock() == 0);
    assert(g_got == 1);
    puts("01-01 OK");
    return 0;
}
