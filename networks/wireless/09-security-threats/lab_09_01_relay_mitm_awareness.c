/*
 * Lab 09-01 — Relay / MITM awareness flags
 *
 * WHY: Defensive: detect distance-bounding absence and unexpected dual presence.
 *
 * WORKED EXAMPLE: flag relay risk when RTT budget exceeded.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdio.h>
#include "sim/sim.h"

int relay_risk(unsigned rtt_us, unsigned budget_us, int unexpected_second_reader) {
    if (unexpected_second_reader) return 1;
    if (rtt_us > budget_us) return 1;
    return 0;
}

int main(void) {
    sim_reset_all();
    assert(relay_risk(80, 100, 0) == 0);
    assert(relay_risk(250, 100, 0) == 1);
    assert(relay_risk(10, 100, 1) == 1);
    puts("09-01 OK");
    return 0;
}
