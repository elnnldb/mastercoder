/*
 * Lab 12-01 — Counter sample
 *
 * WHY: Profilers sample counts. Rate = delta_count / delta_time.
 *
 * WORKED EXAMPLE: 1e6 events in 0.01s → 1e8 /s.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdio.h>

double event_rate(unsigned long long c0, unsigned long long c1, double dt) {
    if (dt <= 0) return 0;
    return (double)(c1 - c0) / dt;
}

int main(void) {
    double r = event_rate(0, 1000000ULL, 0.01);
    assert(r > 9.9e7 && r < 1.01e8);
    puts("12-01 OK");
    return 0;
}

