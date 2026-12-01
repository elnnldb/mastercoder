/*
 * Lab 10-02 — advisory locks only
 *
 * WHY: fcntl locks are advisory: a process that never calls F_SETLK can still
 * write the file. Host-simulate two "cooperating" lockers vs one hostile writer.
 *
 * FAILURE MODES:
 *   - assuming_mandatory: believing lock blocks all writers
 *   - unlock_forgotten: holding locks across close of *any* FD to the file
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <errno.h>
#include <fcntl.h>
#include <stdio.h>
#include <string.h>
#include <unistd.h>

typedef enum { LK_NONE = 0, LK_READ, LK_WRITE } host_lk_t;

typedef struct {
    host_lk_t holder; /* single-writer host model for cooperating clients */
} host_lock_t;

static int host_try_lock(host_lock_t *h, host_lk_t want) {
    if (want == LK_NONE)
        return -1;
    if (h->holder == LK_NONE) {
        h->holder = want;
        return 0;
    }
    if (h->holder == LK_READ && want == LK_READ) {
        return 0; /* shared */
    }
    errno = EAGAIN;
    return -1; /* conflict among cooperators */
}

static void host_unlock(host_lock_t *h) {
    h->holder = LK_NONE;
}

static int is_advisory(int mandatory) {
    return !mandatory;
}

int main(void) {
    assert(is_advisory(0));
    assert(!is_advisory(1));

    host_lock_t h = {.holder = LK_NONE};
    assert(host_try_lock(&h, LK_WRITE) == 0);
    errno = 0;
    assert(host_try_lock(&h, LK_WRITE) == -1 && errno == EAGAIN);
    host_unlock(&h);
    assert(host_try_lock(&h, LK_READ) == 0);
    assert(host_try_lock(&h, LK_READ) == 0);
    errno = 0;
    assert(host_try_lock(&h, LK_WRITE) == -1);

    /* Real file: lock held, yet non-cooperating write still succeeds. */
    char path[64];
    memcpy(path, "/tmp/mc_unix_10b_XXXXXX", 24);
    int fd = mkstemp(path);
    assert(fd >= 0);

    struct flock fl;
    memset(&fl, 0, sizeof fl);
    fl.l_type = F_WRLCK;
    fl.l_whence = SEEK_SET;
    assert(fcntl(fd, F_SETLK, &fl) == 0);

    int hostile = open(path, O_WRONLY | O_APPEND);
    assert(hostile >= 0);
    /* Advisory: write is NOT blocked by our lock. */
    assert(write(hostile, "X", 1) == 1);
    assert(close(hostile) == 0);

    fl.l_type = F_UNLCK;
    assert(fcntl(fd, F_SETLK, &fl) == 0);

    assert(lseek(fd, 0, SEEK_SET) == 0);
    char buf[8];
    ssize_t n = read(fd, buf, sizeof buf);
    assert(n == 1 && buf[0] == 'X');

    close(fd);
    unlink(path);
    puts("10-02 OK");
    return 0;
}
