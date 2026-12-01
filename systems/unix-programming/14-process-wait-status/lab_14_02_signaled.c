/*
 * Lab 14-02 — signaled vs exited
 *
 * WHY: WIFSIGNALED / WTERMSIG distinguish kill(signal) death from exit().
 * Prefer a controlled self-signal in a child over killing the test process.
 *
 * FAILURE MODES:
 *   - confuse_exit_signal
 *   - unhandled_core_bit: WCOREDUMP is optional; do not require it
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <signal.h>
#include <stdio.h>
#include <sys/wait.h>
#include <unistd.h>

static int died_signal(int exited, int signaled) {
    return !exited && signaled;
}

static int fork_signal_death(int sig) {
    pid_t pid = fork();
    assert(pid >= 0);
    if (pid == 0) {
        /* Reset to default disposition then raise. */
        signal(sig, SIG_DFL);
        raise(sig);
        _exit(127); /* should be unreachable */
    }
    int status = 0;
    assert(waitpid(pid, &status, 0) == pid);
    return status;
}

static int fork_clean_exit(int code) {
    pid_t pid = fork();
    assert(pid >= 0);
    if (pid == 0)
        _exit(code);
    int status = 0;
    assert(waitpid(pid, &status, 0) == pid);
    return status;
}

int main(void) {
    assert(died_signal(0, 1));
    assert(!died_signal(1, 0));

    int st_exit = fork_clean_exit(7);
    assert(WIFEXITED(st_exit));
    assert(WEXITSTATUS(st_exit) == 7);
    assert(!WIFSIGNALED(st_exit));
    assert(!died_signal(WIFEXITED(st_exit), WIFSIGNALED(st_exit)));

    int st_sig = fork_signal_death(SIGTERM);
    assert(WIFSIGNALED(st_sig));
    assert(WTERMSIG(st_sig) == SIGTERM);
    assert(!WIFEXITED(st_sig));
    assert(died_signal(WIFEXITED(st_sig), WIFSIGNALED(st_sig)));

    int st_usr = fork_signal_death(SIGUSR1);
    assert(WIFSIGNALED(st_usr));
    assert(WTERMSIG(st_usr) == SIGUSR1);

    puts("14-02 OK");
    return 0;
}
