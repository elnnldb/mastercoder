/*
 * Lab 02-01 — need loop (write_all / read_n)
 *
 * WHY: write/read may transfer fewer bytes than requested. Production I/O
 * always loops until the full request completes or a hard error occurs.
 *
 * FAILURE MODES:
 *   - short_write_ignored: truncating payload silently
 *   - short_read_eof: EOF before n bytes
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <errno.h>
#include <fcntl.h>
#include <stdio.h>
#include <string.h>
#include <unistd.h>

/* Caps each write() to at most `cap` bytes to simulate short writes. */
static ssize_t write_capped(int fd, const void *buf, size_t len, size_t cap) {
    size_t n = len < cap ? len : cap;
    return write(fd, buf, n);
}

static ssize_t write_all(int fd, const void *buf, size_t len) {
    const char *p = buf;
    size_t left = len;
    while (left > 0) {
        /* Simulate short writes with a 3-byte cap. */
        ssize_t n = write_capped(fd, p, left, 3);
        if (n < 0) {
            if (errno == EINTR)
                continue; /* FAILURE: eintr_without_retry if caller returns */
            return -1;
        }
        if (n == 0)
            return -1; /* FAILURE: short_write_zero */
        p += n;
        left -= (size_t)n;
    }
    return (ssize_t)len;
}

static ssize_t read_n(int fd, void *buf, size_t len) {
    char *p = buf;
    size_t left = len;
    while (left > 0) {
        ssize_t n = read(fd, p, left);
        if (n < 0) {
            if (errno == EINTR)
                continue;
            return -1;
        }
        if (n == 0)
            return (ssize_t)(len - left); /* FAILURE: short_read_eof */
        p += n;
        left -= (size_t)n;
    }
    return (ssize_t)len;
}

int main(void) {
    char path[64];
    memcpy(path, "/tmp/mc_unix_02_XXXXXX", 23);
    int fd = mkstemp(path);
    assert(fd >= 0);

    const char *msg = "abcdefghijklmnopqrstuvwxyz"; /* 26 bytes → multiple caps */
    assert(write_all(fd, msg, strlen(msg)) == (ssize_t)strlen(msg));

    assert(lseek(fd, 0, SEEK_SET) == 0);
    char buf[64];
    assert(read_n(fd, buf, strlen(msg)) == (ssize_t)strlen(msg));
    buf[strlen(msg)] = '\0';
    assert(strcmp(buf, msg) == 0);

    /* Partial read of first 5 bytes */
    assert(lseek(fd, 0, SEEK_SET) == 0);
    assert(read_n(fd, buf, 5) == 5);
    buf[5] = '\0';
    assert(strcmp(buf, "abcde") == 0);

    /* EOF before request: file has 26 bytes, ask for 40 */
    assert(lseek(fd, 0, SEEK_SET) == 0);
    ssize_t got = read_n(fd, buf, 40);
    assert(got == 26);

    assert(close(fd) == 0);
    unlink(path);
    puts("02-01 OK");
    return 0;
}
