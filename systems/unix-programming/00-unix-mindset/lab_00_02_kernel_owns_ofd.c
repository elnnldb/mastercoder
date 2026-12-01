/*
 * Lab 00-02 — kernel owns OFD
 *
 * WHY: User space holds an FD index; the open file description (offset,
 * status flags) lives in the kernel and is shared across dup'd FDs.
 *
 * FAILURE MODES:
 *   - ofd_confusion: assuming each FD has a private offset after dup
 *   - close_one_kills_all: closing one dup must not invalidate the other
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <errno.h>
#include <fcntl.h>
#include <stdio.h>
#include <string.h>
#include <unistd.h>

static int make_temp(char *path, size_t n) {
    if (n < 32)
        return -1;
    memcpy(path, "/tmp/mc_unix_00b_XXXXXX", 24);
    return mkstemp(path);
}

/* Write payload, then prove two FDs share the same OFD offset. */
static void prove_shared_offset(int fd_a, int fd_b) {
    const char *msg = "kernel-ofd";
    size_t len = strlen(msg);
    assert(write(fd_a, msg, len) == (ssize_t)len);

    /* Seek via fd_a; fd_b must observe the same offset. */
    off_t off_a = lseek(fd_a, 0, SEEK_CUR);
    off_t off_b = lseek(fd_b, 0, SEEK_CUR);
    assert(off_a == (off_t)len);
    assert(off_b == off_a);

    /* Rewind via fd_b; fd_a offset moves too. */
    assert(lseek(fd_b, 0, SEEK_SET) == 0);
    assert(lseek(fd_a, 0, SEEK_CUR) == 0);

    char buf[32];
    ssize_t n = read(fd_a, buf, len);
    assert(n == (ssize_t)len);
    buf[len] = '\0';
    assert(strcmp(buf, msg) == 0);
}

int main(void) {
    char path[64];
    int fd = make_temp(path, sizeof path);
    assert(fd >= 0);

    int dup_fd = dup(fd);
    assert(dup_fd >= 0);
    assert(dup_fd != fd);

    prove_shared_offset(fd, dup_fd);

    /* Close one; the other remains live (separate FD table slots). */
    assert(close(fd) == 0);
    /* FAILURE: use_after_close on fd — do not touch fd after this. */
    char probe[4];
    ssize_t r = read(dup_fd, probe, sizeof probe);
    assert(r == 0); /* EOF at end after earlier read */

    assert(close(dup_fd) == 0);
    unlink(path);
    puts("00-02 OK");
    return 0;
}
