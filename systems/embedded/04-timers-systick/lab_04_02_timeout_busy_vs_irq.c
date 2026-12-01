/*
 * Lab 04-02 — Busy-wait vs interrupt-driven timeout
 *
 * WHY: Busy-wait burns CPU and blocks IRQs' useful work; soft timers scale better.
 *
 * WORKED EXAMPLE: wait_until via busy advance vs flag set from tick ISR.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdint.h>
#include <stdio.h>
#include "sim/sim.h"

static volatile int timed_out;
static volatile uint32_t deadline;

static void systick_isr(void) {
    if (sim_systick_now() >= deadline) {
        timed_out = 1;
    }
}

void busy_wait_ms(uint32_t ms) {
    uint32_t t0 = sim_systick_now();
    sim_busy_wait_until(t0 + ms);
}

int soft_timeout_arm(uint32_t ms) {
    timed_out = 0;
    deadline = sim_systick_now() + ms;
    return 0;
}

int soft_timeout_expired(void) {
    return timed_out;
}

int main(void) {
    sim_reset_all();
    sim_irq_register(SIM_IRQ_SYSTICK, systick_isr);
    sim_systick_config(1, 1);

    uint32_t t0 = sim_systick_now();
    busy_wait_ms(10);
    assert(sim_systick_now() == t0 + 10);

    soft_timeout_arm(7);
    assert(!soft_timeout_expired());
    sim_systick_advance(6);
    assert(!soft_timeout_expired());
    sim_systick_advance(1);
    assert(soft_timeout_expired());
    puts("04-02 OK");
    return 0;
}
