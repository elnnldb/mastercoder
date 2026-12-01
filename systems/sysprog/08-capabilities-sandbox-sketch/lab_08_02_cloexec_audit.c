/*
 * Lab 08-02 — FD close-on-exec audit
 *
 * WHY: Leaking sockets/files across exec is a top privilege/isolation bug.
 * O_CLOEXEC / FD_CLOEXEC must be the default for new descriptors.
 *
 * WORKED EXAMPLE: open with O_CLOEXEC; verify FD_CLOEXEC bit via fcntl.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <fcntl.h>
#include <stdio.h>
#include <unistd.h>

int fd_has_cloexec(int fd) {
    int flags = fcntl(fd, F_GETFD);
    if (flags < 0) return 0;
    return (flags & FD_CLOEXEC) ? 1 : 0;
}

int open_cloexec_tmp(void) {
    char path[] = "/tmp/sysprog_ce_XXXXXX";
    int fd = mkstemp(path);
    if (fd < 0) return -1;
    unlink(path); /* still hold fd */
    int flags = fcntl(fd, F_GETFD);
    if (flags < 0) { close(fd); return -1; }
    if (fcntl(fd, F_SETFD, flags | FD_CLOEXEC) < 0) { close(fd); return -1; }
    return fd;
}

int main(void) {
    int fd = open_cloexec_tmp();
    assert(fd >= 0);
    assert(fd_has_cloexec(fd));
    close(fd);
    /* pipe without cloexec should report 0 unless platform sets it */
    int p[2];
    assert(pipe(p) == 0);
    /* Explicitly clear to test helper */
    fcntl(p[0], F_SETFD, 0);
    assert(!fd_has_cloexec(p[0]));
    close(p[0]);
    close(p[1]);
    puts("08-02 OK");
    return 0;
}
