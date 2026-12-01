#ifndef MASTERCODER_SIM_RTC_H
#define MASTERCODER_SIM_RTC_H

#include <stdint.h>

/* Host sketch: free-running second counter + calendar fields + alarm. */

typedef struct {
    uint16_t year; /* e.g. 2026 */
    uint8_t month; /* 1..12 */
    uint8_t day;   /* 1..28 sketch (no leap logic) */
    uint8_t hour;  /* 0..23 */
    uint8_t min;   /* 0..59 */
    uint8_t sec;   /* 0..59 */
} sim_rtc_calendar_t;

void sim_rtc_reset(void);

int sim_rtc_is_set(void);

/* Rejects invalid fields; marks clock as set and resets counter to 0. */
int sim_rtc_set_calendar(const sim_rtc_calendar_t *cal);

/* Returns -1 if clock unset. */
int sim_rtc_get_calendar(sim_rtc_calendar_t *out);

uint32_t sim_rtc_counter(void);

/* Advance seconds; updates calendar sketch and may fire alarm. */
void sim_rtc_advance_sec(uint32_t secs);

/* Alarm compares against absolute counter value. */
int sim_rtc_set_alarm(uint32_t counter_deadline);
int sim_rtc_alarm_armed(void);
int sim_rtc_alarm_fired(void);
void sim_rtc_clear_alarm(void);

#endif /* MASTERCODER_SIM_RTC_H */
