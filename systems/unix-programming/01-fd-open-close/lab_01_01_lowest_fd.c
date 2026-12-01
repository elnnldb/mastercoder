/*
 * Lab 01-01 — lowest free fd
 *
 * WHY: POSIX open allocates the lowest unused FD number. Closing a low FD
 * makes it reusable before higher numbers.
 *
 * FAILURE MODES:
 *   - creat_ok_open_ro_missing: O_RDONLY on missing path → ENOENT
 *   - leak_on_error: forgetting close after partial setup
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

static int make_temp(char *path, size_t n) {
    if (n < 32)
        return -1;
    memcpy(path, "/tmp/mc_unix_01_XXXXXX", 23);
    return mkstemp(path);
}

/* Host sketch of lowest-free allocation among a used[] set. */
static int next_fd(const int used[], int n, int soft_max) {
    for (int i = 0; i < soft_max; i++) {
        int taken = 0;
        for (int j = 0; j < n; j++) {
            if (used[j] == i) {
                taken = 1;
                break;
            }
        }
        if (!taken)
            return i;
    }
    return -1; /* FAILURE: fd_table_exhausted */
}

int main(void) {
    int used[] = {0, 1, 2, 4};
    assert(next_fd(used, 4, 16) == 3);
    assert(next_fd(used, 4, 3) == -1);

    char path[64];
    int fd1 = make_temp(path, sizeof path);
    assert(fd1 >= 3);

    int fd2 = open(path, O_RDONLY);
    assert(fd2 >= 0);
    /* Both open; closing the lower one frees that slot for the next open. */
    int lo = fd1 < fd2 ? fd1 : fd2;
    int hi = fd1 < fd2 ? fd2 : fd1;
    assert(close(lo) == 0);

    int fd3 = open(path, O_RDONLY);
    assert(fd3 == lo); /* lowest free reused */

    /* FAILURE: open_ro_missing */
    errno = 0;
    int miss = open("/tmp/mc_unix_01_missing_nope", O_RDONLY);
    assert(miss < 0 && errno == ENOENT);

    /* creat then reopen read-only succeeds */
    char path2[64];
    memcpy(path2, "/tmp/mc_unix_01c_XXXXXX", 24);
    int cfd = mkstemp(path2);
    assert(cfd >= 0);
    assert(close(cfd) == 0);
    int ro = open(path2, O_RDONLY);
    assert(ro >= 0);

    assert(close(hi) == 0);
    assert(close(fd3) == 0);
    assert(close(ro) == 0);
    unlink(path);
    unlink(path2);
    puts("01-01 OK");
    return 0;
}
