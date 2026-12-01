/*
 * Lab 14-01 — Lock hold time
 *
 * WHY: Contention ~ hold_time * arrival_rate. Keep critical sections short.
 *
 * WORKED EXAMPLE: util = lambda * S; if util>=1 saturated.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdio.h>

double lock_util(double arrival_per_s, double hold_s) {
    return arrival_per_s * hold_s;
}

int saturated(double arrival_per_s, double hold_s) {
    return lock_util(arrival_per_s, hold_s) >= 1.0;
}

int main(void) {
    assert(lock_util(100, 0.005) == 0.5);
    assert(!saturated(100, 0.005));
    assert(saturated(100, 0.02));
    puts("14-01 OK");
    return 0;
}

