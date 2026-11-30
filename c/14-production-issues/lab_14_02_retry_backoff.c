/*
 * Lab 14-02 — Retry + backoff budget
 *
 * WHY: Unbounded retries turn a blip into a thundering herd — budget attempts and sleep.
 *
 * WORKED EXAMPLE: retry_call succeeds on 3rd try; fails when budget exhausted.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdio.h>

typedef struct {
    int attempts_used;
    int fail_times; /* fail this many times then succeed */
} Flaky;

typedef enum { CALL_OK, CALL_FAIL } CallStatus;

CallStatus flaky_op(Flaky *f) {
    f->attempts_used++;
    if (f->attempts_used <= f->fail_times) {
        return CALL_FAIL;
    }
    return CALL_OK;
}

typedef struct {
    int max_attempts;
    int base_delay_ms;
    int total_sleep_ms; /* recorded for test — no real sleep */
} RetryPolicy;

CallStatus retry_call(Flaky *f, RetryPolicy *p) {
    for (int i = 0; i < p->max_attempts; i++) {
        if (flaky_op(f) == CALL_OK) {
            return CALL_OK;
        }
        /* Linear backoff recorded (real code would sleep + jitter). */
        p->total_sleep_ms += p->base_delay_ms * (i + 1);
    }
    return CALL_FAIL;
}

int main(void) {
    Flaky f = {.attempts_used = 0, .fail_times = 2};
    RetryPolicy p = {.max_attempts = 5, .base_delay_ms = 10, .total_sleep_ms = 0};
    assert(retry_call(&f, &p) == CALL_OK);
    assert(f.attempts_used == 3);
    assert(p.total_sleep_ms == 10 + 20);

    Flaky f2 = {.attempts_used = 0, .fail_times = 100};
    RetryPolicy p2 = {.max_attempts = 3, .base_delay_ms = 5, .total_sleep_ms = 0};
    assert(retry_call(&f2, &p2) == CALL_FAIL);
    assert(f2.attempts_used == 3);

    puts("14-02 OK");
    return 0;
}
