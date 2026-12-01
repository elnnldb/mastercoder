/*
 * Lab 00-01 — fork + waitpid status
 *
 * WHY: Unreaped children become zombies and leak process-table slots. Production
 * supervisors always wait and decode WIFEXITED / WIFSIGNALED.
 *
 * WORKED EXAMPLE: child exits 42 → parent sees WEXITSTATUS 42.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdio.h>
#include <stdlib.h>
#include <sys/wait.h>
#include <unistd.h>

/* Fork a child that exits with code `code`. Parent returns the wait status bits. */
int fork_exit_status(int code) {
    pid_t pid = fork();
    assert(pid >= 0);
    if (pid == 0) {
        _exit(code); /* WHY: _exit avoids flushing parent's stdio buffers twice */
    }
    int status = 0;
    pid_t w = waitpid(pid, &status, 0);
    assert(w == pid);
    return status;
}

int exit_code_from_status(int status) {
    assert(WIFEXITED(status));
    return WEXITSTATUS(status);
}

int main(void) {
    int st = fork_exit_status(42);
    assert(exit_code_from_status(st) == 42);
    st = fork_exit_status(0);
    assert(exit_code_from_status(st) == 0);
    puts("00-01 OK");
    return 0;
}
