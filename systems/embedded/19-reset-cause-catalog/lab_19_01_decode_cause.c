/*
 * Lab 19-01 — Reset cause bit flags + decode
 *
 * WHY: Field triage starts with “why did we reset?” — sticky flags answer.
 *
 * WORKED EXAMPLE: inject WDT/SOFT; decode primary with POR > … priority.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdio.h>
#include <string.h>
#include "sim/sim.h"

int main(void) {
    sim_reset_all();
    /* Cold boot sketch leaves POR sticky. */
    assert(sim_rstc_get() == SIM_RST_POR);
    assert(strcmp(sim_rstc_decode_primary(sim_rstc_get()), "POR") == 0);

    sim_rstc_clear(SIM_RST_ALL);
    assert(sim_rstc_get() == 0);
    assert(strcmp(sim_rstc_decode_primary(0), "NONE") == 0);

    sim_rstc_or(SIM_RST_WDT | SIM_RST_SOFT);
    assert(sim_rstc_get() == (SIM_RST_WDT | SIM_RST_SOFT));
    /* WDT outranks SOFT. */
    assert(strcmp(sim_rstc_decode_primary(sim_rstc_get()), "WDT") == 0);

    sim_rstc_or(SIM_RST_BOR);
    assert(strcmp(sim_rstc_decode_primary(sim_rstc_get()), "BOR") == 0);

    sim_rstc_or(SIM_RST_POR);
    assert(strcmp(sim_rstc_decode_primary(sim_rstc_get()), "POR") == 0);

    assert(strcmp(sim_rstc_decode_primary(SIM_RST_PIN), "PIN") == 0);
    assert(strcmp(sim_rstc_decode_primary(SIM_RST_LOW_POWER), "LOW_POWER") == 0);

    puts("19-01 OK");
    return 0;
}
