/*
 * Lab 13-01 — timespec normalize + clock_gettime
 *
 * WHY: tv_nsec must be in [0, 1e9). Interval math must normalize carry into
 * tv_sec. Real CLOCK_REALTIME/MONOTONIC samples must already be normalized.
 *
 * FAILURE MODES:
 *   - nsec_oob: nsec >= 1e9 or negative
 *   - clock_gettime_fail
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdio.h>
#include <time.h>

static int ts_ok(long sec, long nsec) {
    return sec >= 0 && nsec >= 0 && nsec < 1000000000L;
}

static int ts_normalize(struct timespec *ts) {
    if (!ts)
        return -1;
    while (ts->tv_nsec >= 1000000000L) {
        ts->tv_nsec -= 1000000000L;
        ts->tv_sec += 1;
    }
    while (ts->tv_nsec < 0) {
        ts->tv_nsec += 1000000000L;
        ts->tv_sec -= 1;
    }
    if (ts->tv_sec < 0)
        return -1;
    return ts_ok(ts->tv_sec, ts->tv_nsec) ? 0 : -1;
}

static int ts_add(struct timespec *a, const struct timespec *b) {
    a->tv_sec += b->tv_sec;
    a->tv_nsec += b->tv_nsec;
    return ts_normalize(a);
}

int main(void) {
    assert(ts_ok(1, 0));
    assert(!ts_ok(1, 1000000000L));
    assert(!ts_ok(-1, 0));
    assert(!ts_ok(0, -1));

    struct timespec t = {.tv_sec = 1, .tv_nsec = 1500000000L};
    assert(ts_normalize(&t) == 0);
    assert(t.tv_sec == 2 && t.tv_nsec == 500000000L);

    struct timespec a = {.tv_sec = 0, .tv_nsec = 800000000L};
    struct timespec b = {.tv_sec = 0, .tv_nsec = 300000000L};
    assert(ts_add(&a, &b) == 0);
    assert(a.tv_sec == 1 && a.tv_nsec == 100000000L);

    struct timespec now;
    assert(clock_gettime(CLOCK_REALTIME, &now) == 0);
    assert(ts_ok(now.tv_sec, now.tv_nsec));

    assert(clock_gettime(CLOCK_MONOTONIC, &now) == 0);
    assert(ts_ok(now.tv_sec, now.tv_nsec));

    puts("13-01 OK");
    return 0;
}
