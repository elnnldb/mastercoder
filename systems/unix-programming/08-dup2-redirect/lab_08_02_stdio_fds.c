/*
 * Lab 08-02 — stdio FD constants
 *
 * WHY: STDIN_FILENO/STDOUT_FILENO/STDERR_FILENO are 0/1/2. Programs inherit
 * them; redirecting via dup2 changes where printf/fwrite go after fflush.
 *
 * FAILURE MODES:
 *   - wrong_stdio_const: hardcoding wrong numbers
 *   - redirect_without_flush: buffered data goes to old OFD
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <errno.h>
#include <fcntl.h>
#include <stdio.h>
#include <string.h>
#include <unistd.h>

static int is_stdio(int fd) {
    return fd == STDIN_FILENO || fd == STDOUT_FILENO || fd == STDERR_FILENO;
}

int main(void) {
    assert(STDIN_FILENO == 0);
    assert(STDOUT_FILENO == 1);
    assert(STDERR_FILENO == 2);
    assert(is_stdio(0) && is_stdio(1) && is_stdio(2));
    assert(!is_stdio(3));

    char path[64];
    memcpy(path, "/tmp/mc_unix_08b_XXXXXX", 24);
    int fd = mkstemp(path);
    assert(fd >= 0);

    /* Save real stdout, redirect STDOUT_FILENO to temp, write, restore. */
    int saved = dup(STDOUT_FILENO);
    assert(saved >= 0);
    assert(fflush(stdout) == 0);
    assert(dup2(fd, STDOUT_FILENO) == STDOUT_FILENO);

    const char *line = "stdio-via-dup2\n";
    assert(write(STDOUT_FILENO, line, strlen(line)) == (ssize_t)strlen(line));
    assert(fflush(stdout) == 0);

    assert(dup2(saved, STDOUT_FILENO) == STDOUT_FILENO);
    assert(close(saved) == 0);

    assert(lseek(fd, 0, SEEK_SET) == 0);
    char buf[64];
    ssize_t n = read(fd, buf, sizeof buf - 1);
    assert(n == (ssize_t)strlen(line));
    buf[n] = '\0';
    assert(strcmp(buf, line) == 0);

    /* Stdio FDs remain open and valid numbers */
    assert(fcntl(STDIN_FILENO, F_GETFD) >= 0);
    assert(fcntl(STDOUT_FILENO, F_GETFD) >= 0);
    assert(fcntl(STDERR_FILENO, F_GETFD) >= 0);

    assert(close(fd) == 0);
    unlink(path);
    puts("08-02 OK");
    return 0;
}
