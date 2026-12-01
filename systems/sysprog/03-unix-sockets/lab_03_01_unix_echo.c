/*
 * Lab 03-01 — AF_UNIX stream echo
 *
 * WHY: Local IPC with socket semantics (accept/connect). Framing still required
 * for messages; this lab echoes a fixed small payload.
 *
 * WORKED EXAMPLE: server binds pathname socket; client sends "hi"; gets "hi".
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/socket.h>
#include <sys/un.h>
#include <sys/wait.h>
#include <unistd.h>

static void fill_addr(struct sockaddr_un *addr, const char *path) {
    memset(addr, 0, sizeof *addr);
    addr->sun_family = AF_UNIX;
    assert(strlen(path) + 1 < sizeof addr->sun_path);
    memcpy(addr->sun_path, path, strlen(path) + 1);
}

int unix_echo_once(void) {
    char dir[] = "/tmp/sysprog_ux_XXXXXX";
    assert(mkdtemp(dir) != NULL);
    char path[256];
    snprintf(path, sizeof path, "%s/echo.sock", dir);
    unlink(path);

    int lfd = socket(AF_UNIX, SOCK_STREAM, 0);
    assert(lfd >= 0);
    struct sockaddr_un addr;
    fill_addr(&addr, path);
    assert(bind(lfd, (struct sockaddr *)&addr, sizeof addr) == 0);
    assert(listen(lfd, 1) == 0);

    pid_t pid = fork();
    assert(pid >= 0);
    if (pid == 0) {
        close(lfd);
        int cfd = socket(AF_UNIX, SOCK_STREAM, 0);
        if (cfd < 0) _exit(1);
        if (connect(cfd, (struct sockaddr *)&addr, sizeof addr) != 0) _exit(2);
        assert(write(cfd, "hi", 2) == 2);
        char buf[8] = {0};
        ssize_t n = read(cfd, buf, sizeof buf);
        close(cfd);
        if (n != 2 || memcmp(buf, "hi", 2) != 0) _exit(3);
        _exit(0);
    }

    int afd = accept(lfd, NULL, NULL);
    assert(afd >= 0);
    char buf[8] = {0};
    ssize_t n = read(afd, buf, sizeof buf);
    assert(n == 2);
    assert(write(afd, buf, 2) == 2);
    close(afd);
    close(lfd);

    int status = 0;
    assert(waitpid(pid, &status, 0) == pid);
    unlink(path);
    rmdir(dir);
    assert(WIFEXITED(status) && WEXITSTATUS(status) == 0);
    return 0;
}

int main(void) {
    assert(unix_echo_once() == 0);
    puts("03-01 OK");
    return 0;
}
