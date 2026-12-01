/*
 * Lab 02-02 — named FIFO round-trip
 *
 * WHY: FIFOs connect unrelated processes via a path. Open order matters —
 * without O_NONBLOCK, open blocks until the other end opens.
 *
 * WORKED EXAMPLE: mkfifo in temp dir; writer/reader across fork.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <errno.h>
#include <fcntl.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/stat.h>
#include <sys/wait.h>
#include <unistd.h>

int fifo_roundtrip(void) {
    char dir[] = "/tmp/sysprog_fifo_XXXXXX";
    assert(mkdtemp(dir) != NULL);
    char path[256];
    snprintf(path, sizeof path, "%s/f.fifo", dir);
    assert(mkfifo(path, 0600) == 0);

    pid_t pid = fork();
    assert(pid >= 0);
    if (pid == 0) {
        int rfd = open(path, O_RDONLY);
        if (rfd < 0) _exit(1);
        char buf[32];
        ssize_t n = read(rfd, buf, sizeof buf);
        close(rfd);
        if (n != 4 || memcmp(buf, "pong", 4) != 0) _exit(2);
        _exit(0);
    }

    int wfd = open(path, O_WRONLY);
    assert(wfd >= 0);
    assert(write(wfd, "pong", 4) == 4);
    close(wfd);

    int status = 0;
    assert(waitpid(pid, &status, 0) == pid);
    unlink(path);
    rmdir(dir);
    assert(WIFEXITED(status) && WEXITSTATUS(status) == 0);
    return 0;
}

int main(void) {
    assert(fifo_roundtrip() == 0);
    puts("02-02 OK");
    return 0;
}
