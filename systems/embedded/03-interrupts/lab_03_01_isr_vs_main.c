/*
 * Lab 03-01 — ISR vs main: flag handoff
 *
 * WHY: Doing heavy work in the ISR starves the system; flags/queues are the pattern.
 *
 * WORKED EXAMPLE: GPIO IRQ sets a volatile flag; main consumes it.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdint.h>
#include <stdio.h>
#include "sim/sim.h"

#define IRQ_GPIO 3

static volatile int gpio_event;
static volatile unsigned isr_hits;

static void gpio_isr(void) {
    /* WHY: ISR only records the event — main decides policy. */
    gpio_event = 1;
    isr_hits++;
}

int main_consume(void) {
    if (!gpio_event) {
        return 0;
    }
    gpio_event = 0;
    return 1;
}

int main(void) {
    sim_reset_all();
    gpio_event = 0;
    isr_hits = 0;
    sim_irq_register(IRQ_GPIO, gpio_isr);
    sim_irq_enable(IRQ_GPIO);
    assert(main_consume() == 0);
    sim_irq_pend(IRQ_GPIO);
    sim_irq_dispatch();
    assert(isr_hits == 1);
    assert(main_consume() == 1);
    assert(main_consume() == 0);
    puts("03-01 OK");
    return 0;
}
