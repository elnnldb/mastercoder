/*
 * Lab 08-01 — Connection interval energy budget
 *
 * WHY: Faster intervals burn battery; compute TX events per minute.
 *
 * WORKED EXAMPLE: events = 60000/interval_ms.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdio.h>
#include "sim/sim.h"

unsigned events_per_minute(unsigned interval_ms) {
    if (interval_ms == 0) return 0;
    return 60000u / interval_ms;
}

unsigned rough_uAh(unsigned events, unsigned uA_per_event) {
    return events * uA_per_event;
}

int main(void) {
    sim_reset_all();
    assert(events_per_minute(30) == 2000);
    assert(events_per_minute(100) == 600);
    assert(rough_uAh(600, 2) == 1200);
    puts("08-01 OK");
    return 0;
}
