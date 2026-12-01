/*
 * Lab 12-01 — Partial scan retry
 *
 * WHY: Field scans flake — retry with backoff and attempt caps.
 *
 * WORKED EXAMPLE: succeed on 3rd try.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdio.h>
#include "sim/sim.h"

typedef int (*flaky_scan_t)(int attempt);

int scan_with_retry(flaky_scan_t fn, int max_attempts) {
    for (int i = 1; i <= max_attempts; i++) {
        if (fn(i) == 0) return 0;
    }
    return -1;
}

static int flaky(int attempt) { return attempt >= 3 ? 0 : -1; }

int main(void) {
    sim_reset_all();
    assert(scan_with_retry(flaky, 2) == -1);
    assert(scan_with_retry(flaky, 3) == 0);
    puts("12-01 OK");
    return 0;
}
