/*
 * Lab 09-01 — Sleep modes sketch
 *
 * WHY: Busy-idle drains batteries; sleep + wake-on-IRQ is the default field pattern.
 *
 * WORKED EXAMPLE: enter SLEEP until IRQ pending; count wakeups.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdint.h>
#include <stdio.h>
#include "sim/sim.h"

#define IRQ_RTC 6

typedef enum { RUN = 0, SLEEP = 1, DEEPSLEEP = 2 } power_mode_t;

static power_mode_t mode;
static unsigned wakeups;

static void rtc_isr(void) {
    mode = RUN;
    wakeups++;
}

void enter_sleep(power_mode_t m) {
    mode = m;
    /* Host sketch: spin until an IRQ becomes pending+enabled, then dispatch. */
    while (sim_irq_pending_mask() == 0) {
        sim_systick_advance(1);
        if (sim_systick_now() > 100) {
            break;
        }
    }
    sim_irq_dispatch();
}

int main(void) {
    sim_reset_all();
    wakeups = 0;
    mode = RUN;
    sim_irq_register(IRQ_RTC, rtc_isr);
    sim_irq_enable(IRQ_RTC);
    sim_irq_pend(IRQ_RTC);
    enter_sleep(SLEEP);
    assert(mode == RUN);
    assert(wakeups == 1);
    puts("09-01 OK");
    return 0;
}
