/*
 * Lab 14-01 — wait status exit code (table + real fork)
 *
 * WHY: WIFEXITED / WEXITSTATUS decode normal termination. Host tables help
 * unit-test decoders; one real fork+wait validates against the kernel.
 *
 * FAILURE MODES:
 *   - misread_signal_as_exit: checking WEXITSTATUS without WIFEXITED
 *   - wait_wrong_pid
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdio.h>
#include <stdlib.h>
#include <sys/wait.h>
#include <unistd.h>

typedef struct {
    int status;
    int exited;
    int code;
} wait_case_t;

/* Host table: synthesize exited statuses the way wait encodes them on this OS
 * by forking once per known code, then reuse decoded expectations. */
static int fork_exit_status(int code) {
    pid_t pid = fork();
    assert(pid >= 0);
    if (pid == 0)
        _exit(code);
    int status = 0;
    assert(waitpid(pid, &status, 0) == pid);
    return status;
}

static int decode_exit(int status, int *code_out) {
    if (!WIFEXITED(status))
        return -1; /* FAILURE: misread_signal_as_exit */
    if (code_out)
        *code_out = WEXITSTATUS(status);
    return 0;
}

int main(void) {
    int codes[] = {0, 1, 42, 255};
    wait_case_t table[4];

    for (int i = 0; i < 4; i++) {
        table[i].status = fork_exit_status(codes[i]);
        table[i].exited = WIFEXITED(table[i].status);
        assert(table[i].exited);
        assert(decode_exit(table[i].status, &table[i].code) == 0);
        assert(table[i].code == codes[i]);
        assert(!WIFSIGNALED(table[i].status));
    }

    /* Host-only sanity on bit width */
    assert((42 & 0xff) == 42);
    assert((256 & 0xff) == 0); /* exit codes are 8-bit */

    puts("14-01 OK");
    return 0;
}
