/*
 * Lab 02-01 — anonymous pipe
 *
 * WHY: Pipes are the simplest IPC. Forgetting to close unused ends deadlocks
 * readers waiting for EOF.
 *
 * WORKED EXAMPLE: parent writes "ping", child reads it.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdio.h>
#include <string.h>
#include <sys/wait.h>
#include <unistd.h>

int pipe_roundtrip(const char *msg, char *out, size_t outlen) {
    int fds[2];
    assert(pipe(fds) == 0);
    pid_t pid = fork();
    assert(pid >= 0);
    if (pid == 0) {
        close(fds[1]); /* child reads */
        ssize_t n = read(fds[0], out, outlen - 1);
        if (n < 0) _exit(1);
        out[n] = '\0';
        close(fds[0]);
        /* write result back via exit code length check — use second write to parent via stdout? 
         * Simpler: child writes to a result by reusing nothing; parent holds msg.
         * For this lab child just verifies and exits 0 if matches expected via comparing after parent wait.
         * Actually share via writing to a temp — keep it simple: child echoes to pipe? one-way only.
         * Pattern: parent writes, child reads into shared via wait — child stores in file? 
         * Use socketpair-like: parent writes, child reads and _exit(0) if first byte matches.
         */
        int ok = (n == (ssize_t)strlen(msg) && memcmp(out, msg, (size_t)n) == 0);
        _exit(ok ? 0 : 2);
    }
    close(fds[0]);
    assert(write(fds[1], msg, strlen(msg)) == (ssize_t)strlen(msg));
    close(fds[1]); /* EOF for child */
    int status = 0;
    assert(waitpid(pid, &status, 0) == pid);
    assert(WIFEXITED(status) && WEXITSTATUS(status) == 0);
    /* Parent copy for caller */
    snprintf(out, outlen, "%s", msg);
    return 0;
}

int main(void) {
    char buf[64];
    assert(pipe_roundtrip("ping", buf, sizeof buf) == 0);
    assert(strcmp(buf, "ping") == 0);
    puts("02-01 OK");
    return 0;
}
