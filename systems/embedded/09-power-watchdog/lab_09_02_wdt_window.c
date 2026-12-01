/*
 * Lab 09-02 — Watchdog window feed + brownout note
 *
 * WHY: Feeding too early (window WDT) or too late both reset the MCU.
 * Brownout detectors freeze clocks — treat BOD as a fault class, not a soft error.
 *
 * WORKED EXAMPLE: open window [min,max]; early/late feed → trip.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdint.h>
#include <stdio.h>
#include "sim/sim.h"

typedef struct {
    uint32_t min_feed;
    uint32_t max_feed;
    uint32_t last_feed;
    int tripped;
    int browned_out;
} wdt_t;

static wdt_t wdt;

void wdt_init(uint32_t min_f, uint32_t max_f) {
    wdt.min_feed = min_f;
    wdt.max_feed = max_f;
    wdt.last_feed = sim_systick_now();
    wdt.tripped = 0;
    wdt.browned_out = 0;
}

int wdt_feed(void) {
    /* NOTE: under brownout, feeding is unreliable — record and fail closed. */
    if (wdt.browned_out) {
        wdt.tripped = 1;
        return -1;
    }
    uint32_t now = sim_systick_now();
    uint32_t dt = now - wdt.last_feed;
    if (dt < wdt.min_feed || dt > wdt.max_feed) {
        wdt.tripped = 1;
        return -1;
    }
    wdt.last_feed = now;
    return 0;
}

int main(void) {
    sim_reset_all();
    wdt_init(5, 20);
    sim_systick_advance(10);
    assert(wdt_feed() == 0);
    sim_systick_advance(2); /* too early */
    assert(wdt_feed() != 0);
    assert(wdt.tripped);

    wdt_init(5, 20);
    sim_systick_advance(10);
    assert(wdt_feed() == 0);
    sim_systick_advance(25); /* too late */
    assert(wdt_feed() != 0);

    wdt_init(5, 20);
    wdt.browned_out = 1; /* BOD asserted */
    sim_systick_advance(10);
    assert(wdt_feed() != 0);
    puts("09-02 OK");
    return 0;
}
