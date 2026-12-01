/*
 * Lab 18-01 — RTC counter + calendar fields
 *
 * WHY: Soft timers die in deep sleep; RTC seconds + calendar outlive VDD drops
 * when VBAT holds.
 *
 * WORKED EXAMPLE: set calendar; advance; assert counter and rolled fields.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdio.h>
#include "sim/sim.h"

int main(void) {
    sim_reset_all();
    assert(!sim_rtc_is_set());

    sim_rtc_calendar_t set = {
        .year = 2026, .month = 3, .day = 1,
        .hour = 23, .min = 59, .sec = 58
    };
    assert(sim_rtc_set_calendar(&set) == 0);
    assert(sim_rtc_is_set());
    assert(sim_rtc_counter() == 0);

    sim_rtc_advance_sec(5); /* 23:59:58 → 00:00:03 next day */
    assert(sim_rtc_counter() == 5);

    sim_rtc_calendar_t got;
    assert(sim_rtc_get_calendar(&got) == 0);
    assert(got.year == 2026);
    assert(got.month == 3);
    assert(got.day == 2);
    assert(got.hour == 0);
    assert(got.min == 0);
    assert(got.sec == 3);

    /* Invalid fields rejected. */
    sim_rtc_calendar_t bad = set;
    bad.month = 13;
    assert(sim_rtc_set_calendar(&bad) == -1);

    puts("18-01 OK");
    return 0;
}
