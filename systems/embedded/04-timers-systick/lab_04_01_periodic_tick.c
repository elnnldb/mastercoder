/*
 * Lab 04-01 — Periodic SysTick
 *
 * WHY: A 1 ms tick underpins soft timers, schedulers, and protocol timeouts.
 *
 * WORKED EXAMPLE: configure period=5; advance 20; expect 4 ISR hits.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdint.h>
#include <stdio.h>
#include "sim/sim.h"

static volatile unsigned ticks;

static void systick_isr(void) {
    ticks++;
}

int main(void) {
    sim_reset_all();
    ticks = 0;
    sim_irq_register(SIM_IRQ_SYSTICK, systick_isr);
    sim_systick_config(5, 1);
    sim_systick_advance(20);
    assert(ticks == 4);
    assert(sim_systick_now() == 20);
    assert(sim_systick_period() == 5);
    puts("04-01 OK");
    return 0;
}
