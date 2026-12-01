/*
 * Lab 03-02 — SEEK_END size
 *
 * WHY: lseek(fd, 0, SEEK_END) yields the size of a regular file. Pair with
 * SEEK_SET to rewrite regions without truncating.
 *
 * FAILURE MODES:
 *   - size_on_pipe: SEEK_END fails on non-seekable FDs (ESPIPE)
 *   - end_negative_delta: seeking before byte 0 via SEEK_END
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <errno.h>
#include <fcntl.h>
#include <stdio.h>
#include <string.h>
#include <sys/stat.h>
#include <unistd.h>

static off_t size_via_seek_end(int fd) {
    off_t end = lseek(fd, 0, SEEK_END);
    return end; /* <0 → FAILURE: not_seekable */
}

static int seek_end_delta(int fd, off_t delta, off_t *out) {
    off_t sz = lseek(fd, 0, SEEK_END);
    if (sz < 0)
        return -1;
    if (sz + delta < 0) {
        errno = EINVAL;
        return -1; /* FAILURE: end_negative_delta */
    }
    off_t r = lseek(fd, delta, SEEK_END);
    if (r < 0)
        return -1;
    if (out)
        *out = r;
    return 0;
}

int main(void) {
    char path[64];
    memcpy(path, "/tmp/mc_unix_03b_XXXXXX", 24);
    int fd = mkstemp(path);
    assert(fd >= 0);

    const char *payload = "seek-end-size-check!!";
    size_t len = strlen(payload);
    assert(write(fd, payload, len) == (ssize_t)len);

    off_t sz = size_via_seek_end(fd);
    assert(sz == (off_t)len);

    struct stat st;
    assert(fstat(fd, &st) == 0);
    assert(st.st_size == sz);

    off_t pos = 0;
    assert(seek_end_delta(fd, -5, &pos) == 0);
    assert(pos == (off_t)len - 5);
    char buf[8];
    assert(read(fd, buf, 5) == 5);
    buf[5] = '\0';
    assert(strcmp(buf, "eck!!") == 0);

    /* FAILURE: end_negative_delta past start */
    errno = 0;
    assert(seek_end_delta(fd, -(off_t)len - 1, &pos) == -1);
    assert(errno == EINVAL);

    /* Non-seekable: pipe → ESPIPE */
    int pfd[2];
    assert(pipe(pfd) == 0);
    errno = 0;
    assert(lseek(pfd[0], 0, SEEK_END) < 0);
    assert(errno == ESPIPE);
    close(pfd[0]);
    close(pfd[1]);

    assert(close(fd) == 0);
    unlink(path);
    puts("03-02 OK");
    return 0;
}
