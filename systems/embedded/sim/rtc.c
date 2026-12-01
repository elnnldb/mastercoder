#include "rtc.h"
#include <string.h>

static int clock_set;
static uint32_t counter;
static sim_rtc_calendar_t cal;
static int alarm_armed;
static uint32_t alarm_at;
static int alarm_fired;

static int valid_cal(const sim_rtc_calendar_t *c) {
    if (!c) {
        return 0;
    }
    if (c->month < 1 || c->month > 12) {
        return 0;
    }
    if (c->day < 1 || c->day > 28) {
        return 0; /* simplified month length for host sketch */
    }
    if (c->hour > 23 || c->min > 59 || c->sec > 59) {
        return 0;
    }
    return 1;
}

static void bump_one_sec(void) {
    cal.sec++;
    if (cal.sec < 60) {
        return;
    }
    cal.sec = 0;
    cal.min++;
    if (cal.min < 60) {
        return;
    }
    cal.min = 0;
    cal.hour++;
    if (cal.hour < 24) {
        return;
    }
    cal.hour = 0;
    cal.day++;
    if (cal.day <= 28) {
        return;
    }
    cal.day = 1;
    cal.month++;
    if (cal.month <= 12) {
        return;
    }
    cal.month = 1;
    cal.year++;
}

void sim_rtc_reset(void) {
    clock_set = 0;
    counter = 0;
    memset(&cal, 0, sizeof(cal));
    alarm_armed = 0;
    alarm_at = 0;
    alarm_fired = 0;
}

int sim_rtc_is_set(void) {
    return clock_set;
}

int sim_rtc_set_calendar(const sim_rtc_calendar_t *c) {
    if (!valid_cal(c)) {
        return -1;
    }
    cal = *c;
    counter = 0;
    clock_set = 1;
    alarm_fired = 0;
    return 0;
}

int sim_rtc_get_calendar(sim_rtc_calendar_t *out) {
    if (!clock_set || !out) {
        return -1;
    }
    *out = cal;
    return 0;
}

uint32_t sim_rtc_counter(void) {
    return counter;
}

void sim_rtc_advance_sec(uint32_t secs) {
    if (!clock_set) {
        return;
    }
    for (uint32_t i = 0; i < secs; i++) {
        counter++;
        bump_one_sec();
        if (alarm_armed && counter >= alarm_at) {
            alarm_fired = 1;
        }
    }
}

int sim_rtc_set_alarm(uint32_t counter_deadline) {
    if (!clock_set) {
        return -1;
    }
    alarm_at = counter_deadline;
    alarm_armed = 1;
    alarm_fired = 0;
    if (counter >= alarm_at) {
        alarm_fired = 1;
    }
    return 0;
}

int sim_rtc_alarm_armed(void) {
    return alarm_armed;
}

int sim_rtc_alarm_fired(void) {
    return alarm_fired;
}

void sim_rtc_clear_alarm(void) {
    alarm_armed = 0;
    alarm_fired = 0;
}
