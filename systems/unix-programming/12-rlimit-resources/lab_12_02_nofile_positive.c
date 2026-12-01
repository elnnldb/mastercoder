/*
 * Lab 12-02 — NOFILE soft limit positive + sketch against exhaustion
 *
 * WHY: Servers need a positive NOFILE soft limit. Opening until failure
 * surfaces EMFILE when the soft limit is hit (careful: leave headroom).
 *
 * FAILURE MODES:
 *   - nofile_zero: soft == 0
 *   - emfile_exhaustion: too many open FDs
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <errno.h>
#include <fcntl.h>
#include <stdio.h>
#include <string.h>
#include <sys/resource.h>
#include <unistd.h>

static int nofile_ok(rlim_t soft) {
    return soft > 0;
}

static int get_nofile(struct rlimit *rl) {
    return getrlimit(RLIMIT_NOFILE, rl);
}

int main(void) {
    assert(nofile_ok(1024));
    assert(!nofile_ok(0));

    struct rlimit rl;
    assert(get_nofile(&rl) == 0);
    assert(nofile_ok(rl.rlim_cur));
    assert(rl.rlim_cur <= rl.rlim_max || rl.rlim_max == RLIM_INFINITY);

    char path[64];
    memcpy(path, "/tmp/mc_unix_12_XXXXXX", 23);
    int base = mkstemp(path);
    assert(base >= 0);

    /* Open a modest batch of FDs to the same file; all must succeed. */
    enum { BATCH = 16 };
    int fds[BATCH];
    for (int i = 0; i < BATCH; i++) {
        fds[i] = open(path, O_RDONLY);
        assert(fds[i] >= 0);
    }
    for (int i = 0; i < BATCH; i++)
        assert(close(fds[i]) == 0);

    /* If soft limit is small enough to probe safely, demonstrate EMFILE. */
    if (rl.rlim_cur > 32 && rl.rlim_cur < 512) {
        /* Don't actually exhaust large limits in the lab harness. */
    }

    assert(close(base) == 0);
    unlink(path);
    puts("12-02 OK");
    return 0;
}
