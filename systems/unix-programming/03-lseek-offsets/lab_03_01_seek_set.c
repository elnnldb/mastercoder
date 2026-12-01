/*
 * Lab 03-01 — SEEK_SET / SEEK_CUR
 *
 * WHY: File offsets are absolute (SEEK_SET) or relative (SEEK_CUR). Negative
 * absolute offsets must be rejected before calling lseek.
 *
 * FAILURE MODES:
 *   - negative_offset: SEEK_SET with off < 0
 *   - seek_past_without_check: reading past EOF returns 0, not error
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <errno.h>
#include <fcntl.h>
#include <stdio.h>
#include <string.h>
#include <unistd.h>

static int seek_set_checked(int fd, off_t pos, off_t *out) {
    if (pos < 0) {
        errno = EINVAL;
        return -1; /* FAILURE: negative_offset */
    }
    off_t r = lseek(fd, pos, SEEK_SET);
    if (r < 0)
        return -1;
    if (out)
        *out = r;
    return 0;
}

static int seek_cur_checked(int fd, off_t delta, off_t *out) {
    off_t cur = lseek(fd, 0, SEEK_CUR);
    if (cur < 0)
        return -1;
    if (cur + delta < 0) {
        errno = EINVAL;
        return -1; /* FAILURE: negative_offset via CUR */
    }
    off_t r = lseek(fd, delta, SEEK_CUR);
    if (r < 0)
        return -1;
    if (out)
        *out = r;
    return 0;
}

int main(void) {
    char path[64];
    memcpy(path, "/tmp/mc_unix_03_XXXXXX", 23);
    int fd = mkstemp(path);
    assert(fd >= 0);

    const char *data = "0123456789ABCDEF";
    assert(write(fd, data, strlen(data)) == (ssize_t)strlen(data));

    off_t pos = -1;
    assert(seek_set_checked(fd, 0, &pos) == 0 && pos == 0);
    assert(seek_set_checked(fd, 10, &pos) == 0 && pos == 10);

    char buf[8];
    assert(read(fd, buf, 4) == 4);
    buf[4] = '\0';
    assert(strcmp(buf, "ABCD") == 0);

    /* SEEK_CUR back 4 → at 'A' again */
    assert(seek_cur_checked(fd, -4, &pos) == 0 && pos == 10);
    assert(read(fd, buf, 1) == 1 && buf[0] == 'A');

    /* FAILURE: negative_offset */
    errno = 0;
    assert(seek_set_checked(fd, (off_t)-1, &pos) == -1);
    assert(errno == EINVAL);

    /* Past EOF: seek succeeds, read returns 0 */
    assert(seek_set_checked(fd, 100, &pos) == 0 && pos == 100);
    assert(read(fd, buf, 1) == 0);

    assert(close(fd) == 0);
    unlink(path);
    puts("03-01 OK");
    return 0;
}
