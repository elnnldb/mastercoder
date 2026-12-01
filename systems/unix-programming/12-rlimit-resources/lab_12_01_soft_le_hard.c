/*
 * Lab 12-01 — soft ≤ hard rlimit check
 *
 * WHY: Soft limits are the effective ceiling; hard limits are the ceiling a
 * non-privileged process cannot raise soft above. getrlimit(RLIMIT_CPU) and
 * RLIMIT_NOFILE are common production knobs.
 *
 * FAILURE MODES:
 *   - soft_gt_hard: invalid proposed limits
 *   - getrlimit_fail: unexpected errno
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <errno.h>
#include <stdio.h>
#include <sys/resource.h>
#include <unistd.h>

static int limits_ok(rlim_t soft, rlim_t hard) {
    return soft <= hard;
}

static int fetch_limit(int resource, struct rlimit *rl) {
    if (getrlimit(resource, rl) != 0)
        return -1;
    return 0;
}

static int propose_soft(const struct rlimit *cur, rlim_t new_soft) {
    if (!limits_ok(new_soft, cur->rlim_max))
        return -1; /* FAILURE: soft_gt_hard */
    return 0;
}

int main(void) {
    assert(limits_ok(256, 1024));
    assert(!limits_ok(2000, 1024));

    struct rlimit cpu, nofile;
    assert(fetch_limit(RLIMIT_CPU, &cpu) == 0);
    assert(fetch_limit(RLIMIT_NOFILE, &nofile) == 0);

    assert(limits_ok(cpu.rlim_cur, cpu.rlim_max));
    assert(limits_ok(nofile.rlim_cur, nofile.rlim_max));

    /* Propose soft equal to current hard — ok */
    assert(propose_soft(&nofile, nofile.rlim_max) == 0);

    /* Propose soft above hard — reject without calling setrlimit */
    if (nofile.rlim_max != RLIM_INFINITY) {
        assert(propose_soft(&nofile, nofile.rlim_max + 1) == -1);
    } else {
        /* Infinite hard: any finite soft is ok; still exercise helper. */
        assert(propose_soft(&nofile, nofile.rlim_cur) == 0);
    }

    /* Soft lowering proposal always ok if soft <= hard */
    if (nofile.rlim_cur > 8)
        assert(propose_soft(&nofile, 8) == 0);

    puts("12-01 OK");
    return 0;
}
