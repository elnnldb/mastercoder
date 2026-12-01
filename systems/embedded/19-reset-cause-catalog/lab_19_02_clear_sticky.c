/*
 * Lab 19-02 — Clear sticky reset bits
 *
 * WHY: Uncleared sticky bits make every subsequent boot look like the first
 * failure mode forever.
 *
 * WORKED EXAMPLE: clear WDT only; PIN remains; then clear all.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdio.h>
#include "sim/sim.h"

int main(void) {
    sim_reset_all();
    sim_rstc_clear(SIM_RST_ALL);

    sim_rstc_or(SIM_RST_WDT | SIM_RST_PIN | SIM_RST_SOFT);
    assert(sim_rstc_get() == (SIM_RST_WDT | SIM_RST_PIN | SIM_RST_SOFT));

    sim_rstc_clear(SIM_RST_WDT);
    assert(sim_rstc_get() == (SIM_RST_PIN | SIM_RST_SOFT));
    assert((sim_rstc_get() & SIM_RST_WDT) == 0);

    sim_rstc_clear(SIM_RST_PIN | SIM_RST_SOFT);
    assert(sim_rstc_get() == 0);

    /* Mask ignores unknown high bits. */
    sim_rstc_or(SIM_RST_BOR);
    sim_rstc_clear(0x80000000u | SIM_RST_BOR);
    assert(sim_rstc_get() == 0);

    puts("19-02 OK");
    return 0;
}
