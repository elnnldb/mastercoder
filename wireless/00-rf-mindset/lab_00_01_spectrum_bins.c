/*
 * Lab 00-01 — Spectrum bins as data
 *
 * WHY: RF planning starts with energy in bins, not vendor slogans.
 *
 * WORKED EXAMPLE: fill bins; find peak; estimate duty.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdio.h>
#include "sim/sim.h"

int peak_bin(void) {
    int best = 0;
    int8_t p = sim_rf_bin_power(0);
    for (int i = 1; i < SIM_RF_BINS; i++) {
        int8_t q = sim_rf_bin_power(i);
        if (q > p) { p = q; best = i; }
    }
    return best;
}

int main(void) {
    sim_reset_all();
    sim_rf_set_bin_power(3, -40);
    sim_rf_set_bin_power(7, -20);
    sim_rf_set_bin_power(7, -15);
    assert(peak_bin() == 7);
    assert(sim_rf_bin_power(3) == -40);
    assert(sim_rf_duty_permille(100, 1000) == 100);
    puts("00-01 OK");
    return 0;
}
