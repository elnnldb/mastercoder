/*
 * Lab 13-02 — monotonic deltas; reject backwards
 *
 * WHY: Elapsed time must use CLOCK_MONOTONIC (or MONOTONIC_RAW). Realtime can
 * jump backward on NTP step. Reject negative deltas as clock skew sketches.
 *
 * FAILURE MODES:
 *   - backwards_clock: end < start
 *   - wrong_clock_for_interval: using REALTIME for duration
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdio.h>
#include <time.h>
#include <unistd.h>

typedef enum { REALTIME = 0, MONOTONIC } clock_kind;

static int interval_clock(clock_kind k) {
    return k == MONOTONIC;
}

static int ts_cmp(const struct timespec *a, const struct timespec *b) {
    if (a->tv_sec != b->tv_sec)
        return (a->tv_sec > b->tv_sec) ? 1 : -1;
    if (a->tv_nsec != b->tv_nsec)
        return (a->tv_nsec > b->tv_nsec) ? 1 : -1;
    return 0;
}

/* Returns 0 and writes delta, or -1 on backwards. */
static int mono_delta(const struct timespec *start, const struct timespec *end,
                      struct timespec *out) {
    if (ts_cmp(end, start) < 0)
        return -1; /* FAILURE: backwards_clock */
    out->tv_sec = end->tv_sec - start->tv_sec;
    out->tv_nsec = end->tv_nsec - start->tv_nsec;
    if (out->tv_nsec < 0) {
        out->tv_nsec += 1000000000L;
        out->tv_sec -= 1;
    }
    return 0;
}

int main(void) {
    assert(interval_clock(MONOTONIC));
    assert(!interval_clock(REALTIME));

    struct timespec t0, t1, d;
    assert(clock_gettime(CLOCK_MONOTONIC, &t0) == 0);
    /* Busy-wait tiny interval without depending on nanosleep availability quirks */
    for (volatile int i = 0; i < 100000; i++) {
    }
    assert(clock_gettime(CLOCK_MONOTONIC, &t1) == 0);

    assert(mono_delta(&t0, &t1, &d) == 0);
    assert(d.tv_sec >= 0);
    assert(d.tv_nsec >= 0 && d.tv_nsec < 1000000000L);
    /* Monotonic should not go backwards across the sample pair */
    assert(ts_cmp(&t1, &t0) >= 0);

    /* Explicit backwards reject */
    struct timespec earlier = {.tv_sec = 1, .tv_nsec = 0};
    struct timespec later = {.tv_sec = 2, .tv_nsec = 0};
    assert(mono_delta(&later, &earlier, &d) == -1);
    assert(mono_delta(&earlier, &later, &d) == 0);
    assert(d.tv_sec == 1 && d.tv_nsec == 0);

    /* usleep provides a clearer lower bound on some systems */
    assert(clock_gettime(CLOCK_MONOTONIC, &t0) == 0);
    assert(usleep(2000) == 0); /* 2ms */
    assert(clock_gettime(CLOCK_MONOTONIC, &t1) == 0);
    assert(mono_delta(&t0, &t1, &d) == 0);
    assert(d.tv_sec > 0 || d.tv_nsec >= 1000000L); /* >= ~1ms */

    puts("13-02 OK");
    return 0;
}
