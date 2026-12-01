/*
 * Lab 07-02 — Channel busy score
 *
 * WHY: Pick quieter spectrum bins under interference.
 *
 * WORKED EXAMPLE: score = avg power; pick min.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdio.h>
#include "sim/sim.h"

int quietest_bin(void) {
    int best = 0;
    int8_t p = sim_rf_bin_power(0);
    for (int i = 1; i < SIM_RF_BINS; i++) {
        int8_t q = sim_rf_bin_power(i);
        if (q < p) { p = q; best = i; }
    }
    return best;
}

int main(void) {
    sim_reset_all();
    for (int i = 0; i < SIM_RF_BINS; i++) sim_rf_set_bin_power(i, -40);
    sim_rf_set_bin_power(5, -90);
    sim_rf_set_bin_power(2, -20);
    assert(quietest_bin() == 5);
    puts("07-02 OK");
    return 0;
}
