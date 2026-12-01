/*
 * Lab 07-01 — Duty cycle collision sim
 *
 * WHY: BLE/Wi-Fi coexistence is airtime math before fancy schedulers.
 *
 * WORKED EXAMPLE: count overlapping TX slots.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdio.h>
#include "sim/sim.h"

int main(void) {
    sim_reset_all();
    /* A TX 2/10, B TX 2/10 → collide every 10 when aligned */
    int c = sim_rf_collide(2, 10, 2, 10, 100);
    assert(c == 20);
    assert(sim_rf_collide(1, 10, 1, 10, 10) == 1);
    assert(sim_rf_collide(1, 5, 1, 7, 35) >= 0);
    puts("07-01 OK");
    return 0;
}
