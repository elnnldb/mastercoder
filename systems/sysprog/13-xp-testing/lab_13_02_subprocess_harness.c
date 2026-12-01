/*
 * Lab 13-02 — subprocess lab harness
 *
 * WHY: Process behavior needs a child. A tiny harness forks, runs a callback
 * in the child, and returns exit code to the parent test.
 *
 * WORKED EXAMPLE: child _exit(9) → harness returns 9.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdio.h>
#include <sys/wait.h>
#include <unistd.h>

typedef void (*child_fn)(void *ctx);

int run_in_child(child_fn fn, void *ctx) {
    pid_t pid = fork();
    if (pid < 0) return -1;
    if (pid == 0) {
        fn(ctx);
        _exit(0);
    }
    int status = 0;
    if (waitpid(pid, &status, 0) != pid) return -1;
    if (!WIFEXITED(status)) return -1;
    return WEXITSTATUS(status);
}

static void child_exit9(void *ctx) {
    (void)ctx;
    _exit(9);
}

static void child_ok(void *ctx) {
    int *p = ctx;
    if (p) *p = 1; /* parent memory — not shared; just demonstrate API */
    _exit(0);
}

int main(void) {
    assert(run_in_child(child_exit9, NULL) == 9);
    int dummy = 0;
    assert(run_in_child(child_ok, &dummy) == 0);
    puts("13-02 OK");
    return 0;
}
