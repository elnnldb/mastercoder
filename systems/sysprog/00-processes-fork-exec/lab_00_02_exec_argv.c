/*
 * Lab 00-02 — exec + argv rebuild
 *
 * WHY: Servers and shells rebuild argv then exec. Wrong argv[0] or missing NULL
 * terminator is a classic bug. Prefer execv/execvp family with explicit arrays.
 *
 * WORKED EXAMPLE: exec echo via /bin/echo (or /usr/bin/echo) into a pipe-captured child.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/wait.h>
#include <unistd.h>

/* Run `path` with argv-like args (NULL-terminated). Capture stdout into buf.
 * Returns child exit code. */
int exec_capture(const char *path, char *const argv[], char *buf, size_t buflen) {
    int fds[2];
    assert(pipe(fds) == 0);
    pid_t pid = fork();
    assert(pid >= 0);
    if (pid == 0) {
        close(fds[0]);
        assert(dup2(fds[1], STDOUT_FILENO) >= 0);
        close(fds[1]);
        execv(path, argv);
        _exit(127);
    }
    close(fds[1]);
    size_t n = 0;
    for (;;) {
        if (n + 1 >= buflen) break;
        ssize_t r = read(fds[0], buf + n, buflen - 1 - n);
        if (r < 0) break;
        if (r == 0) break;
        n += (size_t)r;
    }
    buf[n] = '\0';
    close(fds[0]);
    int status = 0;
    assert(waitpid(pid, &status, 0) == pid);
    assert(WIFEXITED(status));
    return WEXITSTATUS(status);
}

int main(void) {
    const char *echo_path = access("/bin/echo", X_OK) == 0 ? "/bin/echo" : "/usr/bin/echo";
    char *argv[] = {(char *)"echo", (char *)"sysprog", (char *)"ok", NULL};
    char buf[256];
    int rc = exec_capture(echo_path, argv, buf, sizeof buf);
    assert(rc == 0);
    assert(strstr(buf, "sysprog") != NULL);
    assert(strstr(buf, "ok") != NULL);
    puts("00-02 OK");
    return 0;
}
