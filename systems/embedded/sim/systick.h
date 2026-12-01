#ifndef MASTERCODER_SIM_SYSTICK_H
#define MASTERCODER_SIM_SYSTICK_H

#include <stdint.h>

#define SIM_IRQ_SYSTICK 0

void sim_systick_reset(void);

/* Configure period in "ticks"; each sim_systick_advance(1) is one time unit. */
void sim_systick_config(uint32_t period, int irq_enable);

uint32_t sim_systick_now(void);
uint32_t sim_systick_period(void);

/* Advance simulated time; may pend SYSTICK IRQ when period elapses. */
void sim_systick_advance(uint32_t delta);

/* Busy-wait helper for labs (advances time + dispatches). */
void sim_busy_wait_until(uint32_t deadline);

#endif /* MASTERCODER_SIM_SYSTICK_H */
