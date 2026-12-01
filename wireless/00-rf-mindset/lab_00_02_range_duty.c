/*
 * Lab 00-02 — Range and duty cycle sketches
 *
 * WHY: Link budget and airtime budgets fail silently in the field.
 *
 * WORKED EXAMPLE: FSPL at 2.4 GHz / 10 m; duty permille.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdio.h>
#include "sim/sim.h"

int main(void) {
    sim_reset_all();
    int fspl = sim_rf_fspl_db(10, 2400);
    /* 20*log10(10)+20*log10(2400)-27.55 ≈ 20+67.6-27.55 ≈ 60 */
    assert(fspl >= 58 && fspl <= 62);
    assert(sim_rf_duty_permille(2000, 10000) == 200);
    assert(sim_rf_duty_permille(0, 1000) == 0);
    puts("00-02 OK");
    return 0;
}
