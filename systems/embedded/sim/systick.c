#include "systick.h"
#include "irq.h"

static uint32_t now;
static uint32_t period;
static uint32_t accum;
static int irq_on;

void sim_systick_reset(void) {
    now = 0;
    period = 0;
    accum = 0;
    irq_on = 0;
}

void sim_systick_config(uint32_t p, int enable_irq) {
    period = p;
    accum = 0;
    irq_on = enable_irq ? 1 : 0;
    if (irq_on) {
        sim_irq_enable(SIM_IRQ_SYSTICK);
    } else {
        sim_irq_disable(SIM_IRQ_SYSTICK);
    }
}

uint32_t sim_systick_now(void) {
    return now;
}

uint32_t sim_systick_period(void) {
    return period;
}

void sim_systick_advance(uint32_t delta) {
    now += delta;
    if (period == 0 || !irq_on) {
        return;
    }
    accum += delta;
    while (accum >= period) {
        accum -= period;
        sim_irq_pend(SIM_IRQ_SYSTICK);
        sim_irq_dispatch();
    }
}

void sim_busy_wait_until(uint32_t deadline) {
    while (now < deadline) {
        sim_systick_advance(1);
        sim_irq_dispatch();
    }
}
