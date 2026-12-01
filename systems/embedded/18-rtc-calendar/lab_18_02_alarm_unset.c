/*
 * Lab 18-02 — Alarm compare + reject unset clock
 *
 * WHY: Alarms and calendar reads on an unset RTC produce silent wrong behavior.
 *
 * WORKED EXAMPLE: unset get/alarm fail; after set, alarm fires at deadline.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdio.h>
#include "sim/sim.h"

int main(void) {
    sim_reset_all();

    sim_rtc_calendar_t out;
    assert(sim_rtc_get_calendar(&out) == -1);
    assert(sim_rtc_set_alarm(10) == -1);
    assert(!sim_rtc_alarm_armed());

    sim_rtc_calendar_t set = {
        .year = 2026, .month = 1, .day = 1,
        .hour = 0, .min = 0, .sec = 0
    };
    assert(sim_rtc_set_calendar(&set) == 0);
    assert(sim_rtc_set_alarm(3) == 0);
    assert(sim_rtc_alarm_armed());
    assert(!sim_rtc_alarm_fired());

    sim_rtc_advance_sec(2);
    assert(!sim_rtc_alarm_fired());
    sim_rtc_advance_sec(1);
    assert(sim_rtc_alarm_fired());
    assert(sim_rtc_counter() == 3);

    sim_rtc_clear_alarm();
    assert(!sim_rtc_alarm_armed());
    assert(!sim_rtc_alarm_fired());

    puts("18-02 OK");
    return 0;
}
