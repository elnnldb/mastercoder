/*
 * Lab 03-02 — pathname socket hygiene
 *
 * WHY: Leftover socket files cause EADDRINUSE. Always unlink before bind when
 * you own the path. Abstract sockets (Linux sun_path[0]==0) are not portable.
 *
 * WORKED EXAMPLE: detect leftover, unlink, bind succeeds; reject too-long paths.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <errno.h>
#include <stdio.h>
#include <string.h>
#include <sys/socket.h>
#include <sys/un.h>
#include <unistd.h>

int path_fits_sun(const char *path) {
    return path && strlen(path) + 1 <= sizeof((struct sockaddr_un *)0)->sun_path;
}

/* Ensure path is free and bind a listen socket. Returns fd or -1. */
int bind_fresh_unix(const char *path) {
    if (!path_fits_sun(path)) return -1;
    unlink(path); /* ignore ENOENT */
    int fd = socket(AF_UNIX, SOCK_STREAM, 0);
    if (fd < 0) return -1;
    struct sockaddr_un addr;
    memset(&addr, 0, sizeof addr);
    addr.sun_family = AF_UNIX;
    memcpy(addr.sun_path, path, strlen(path) + 1);
    if (bind(fd, (struct sockaddr *)&addr, sizeof addr) != 0) {
        close(fd);
        return -1;
    }
    if (listen(fd, 1) != 0) {
        close(fd);
        unlink(path);
        return -1;
    }
    return fd;
}

int main(void) {
    assert(!path_fits_sun(NULL));
    char longp[512];
    memset(longp, 'a', sizeof longp - 1);
    longp[sizeof longp - 1] = '\0';
    assert(!path_fits_sun(longp));

    char dir[] = "/tmp/sysprog_uxh_XXXXXX";
    assert(mkdtemp(dir) != NULL);
    char path[256];
    snprintf(path, sizeof path, "%s/s.sock", dir);

    int fd1 = bind_fresh_unix(path);
    assert(fd1 >= 0);
    close(fd1);
    /* Leftover path exists — bind_fresh must unlink and succeed again */
    int fd2 = bind_fresh_unix(path);
    assert(fd2 >= 0);
    close(fd2);
    unlink(path);
    rmdir(dir);
    puts("03-02 OK");
    return 0;
}
