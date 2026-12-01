/*
 * Lab 09-01 — fcntl F_GETFL / F_SETFL (O_APPEND focus)
 *
 * WHY: Status flags like O_APPEND/O_NONBLOCK live on the OFD and are get/set
 * via fcntl. O_APPEND makes each write go to EOF atomically for the OFD.
 *
 * FAILURE MODES:
 *   - bad_fd: fcntl on closed FD → EBADF
 *   - clobber_flags: SETFL without preserving other bits
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <errno.h>
#include <fcntl.h>
#include <stdio.h>
#include <string.h>
#include <unistd.h>

static int get_fl(int fd) {
    return fcntl(fd, F_GETFL);
}

static int set_fl_or(int fd, int add) {
    int fl = get_fl(fd);
    if (fl < 0)
        return -1;
    return fcntl(fd, F_SETFL, fl | add);
}

static int clear_fl(int fd, int drop) {
    int fl = get_fl(fd);
    if (fl < 0)
        return -1;
    return fcntl(fd, F_SETFL, fl & ~drop);
}

int main(void) {
    char path[64];
    memcpy(path, "/tmp/mc_unix_09_XXXXXX", 23);
    int fd = mkstemp(path);
    assert(fd >= 0);

    int fl = get_fl(fd);
    assert(fl >= 0);
    assert((fl & O_APPEND) == 0);

    assert(set_fl_or(fd, O_APPEND) == 0);
    fl = get_fl(fd);
    assert((fl & O_APPEND) != 0);

    assert(write(fd, "AAA", 3) == 3);
    assert(lseek(fd, 0, SEEK_SET) == 0); /* offset moved, but APPEND ignores it */
    assert(write(fd, "BBB", 3) == 3);

    assert(lseek(fd, 0, SEEK_SET) == 0);
    char buf[16];
    ssize_t n = read(fd, buf, sizeof buf);
    assert(n == 6);
    buf[6] = '\0';
    assert(strcmp(buf, "AAABBB") == 0);

    assert(clear_fl(fd, O_APPEND) == 0);
    assert((get_fl(fd) & O_APPEND) == 0);

    /* Also toggle O_NONBLOCK as a second status flag */
    assert(set_fl_or(fd, O_NONBLOCK) == 0);
    assert((get_fl(fd) & O_NONBLOCK) != 0);
    assert(clear_fl(fd, O_NONBLOCK) == 0);

    /* FAILURE: bad_fd → EBADF */
    assert(close(fd) == 0);
    errno = 0;
    assert(get_fl(fd) < 0);
    assert(errno == EBADF);

    unlink(path);
    puts("09-01 OK");
    return 0;
}
