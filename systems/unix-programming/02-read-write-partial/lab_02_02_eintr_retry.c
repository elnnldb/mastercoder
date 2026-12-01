/*
 * Lab 02-02 — EINTR retry helper
 *
 * WHY: Signal interruption returns -1/EINTR; robust code retries until a
 * non-EINTR result. This lab uses a injectable stub that fails with EINTR
 * a fixed number of times, then succeeds.
 *
 * FAILURE MODES:
 *   - eintr_as_fatal: treating EINTR as hard failure
 *   - infinite_retry: no bound when underlying call always fails
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <errno.h>
#include <fcntl.h>
#include <stdio.h>
#include <string.h>
#include <unistd.h>

typedef struct {
    int remaining_eintr;
    int fd;
    const char *payload;
    size_t len;
    size_t off;
} write_stub_t;

/* Stub write: returns EINTR `remaining_eintr` times, then real short-friendly write. */
static ssize_t stub_write(write_stub_t *s, const void *buf, size_t len) {
    (void)buf;
    if (s->remaining_eintr > 0) {
        s->remaining_eintr--;
        errno = EINTR;
        return -1;
    }
    size_t chunk = len < 4 ? len : 4;
    if (s->off + chunk > s->len)
        chunk = s->len - s->off;
    ssize_t n = write(s->fd, s->payload + s->off, chunk);
    if (n > 0)
        s->off += (size_t)n;
    return n;
}

static int should_retry(int err) {
    return err == EINTR;
}

static ssize_t write_all_retry(write_stub_t *s, size_t total) {
    size_t done = 0;
    int spins = 0;
    const int spin_cap = 64; /* FAILURE: infinite_retry without bound */
    while (done < total) {
        if (++spins > spin_cap)
            return -1;
        ssize_t n = stub_write(s, s->payload + done, total - done);
        if (n < 0) {
            if (should_retry(errno))
                continue;
            return -1;
        }
        if (n == 0)
            return -1;
        done += (size_t)n;
    }
    return (ssize_t)total;
}

static ssize_t read_all_retry(int fd, void *buf, size_t len) {
    char *p = buf;
    size_t left = len;
    while (left > 0) {
        ssize_t n = read(fd, p, left);
        if (n < 0) {
            if (should_retry(errno))
                continue;
            return -1;
        }
        if (n == 0)
            break;
        p += n;
        left -= (size_t)n;
    }
    return (ssize_t)(len - left);
}

int main(void) {
    assert(should_retry(EINTR));
    assert(!should_retry(EIO));
    assert(!should_retry(EAGAIN));

    char path[64];
    memcpy(path, "/tmp/mc_unix_02b_XXXXXX", 24);
    int fd = mkstemp(path);
    assert(fd >= 0);

    const char *msg = "eintr-retry-payload-ok";
    write_stub_t stub = {
        .remaining_eintr = 3,
        .fd = fd,
        .payload = msg,
        .len = strlen(msg),
        .off = 0,
    };
    assert(write_all_retry(&stub, stub.len) == (ssize_t)stub.len);
    assert(stub.remaining_eintr == 0);

    assert(lseek(fd, 0, SEEK_SET) == 0);
    char buf[64];
    assert(read_all_retry(fd, buf, stub.len) == (ssize_t)stub.len);
    buf[stub.len] = '\0';
    assert(strcmp(buf, msg) == 0);

    assert(close(fd) == 0);
    unlink(path);
    puts("02-02 OK");
    return 0;
}
