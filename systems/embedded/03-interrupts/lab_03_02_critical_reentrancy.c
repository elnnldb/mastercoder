/*
 * Lab 03-02 — Critical sections & reentrancy pitfalls
 *
 * WHY: RMW on a shared counter without masking loses increments under IRQ.
 *
 * WORKED EXAMPLE: unsafe++ vs critical-section++; detect nested driver call.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdint.h>
#include <stdio.h>
#include "sim/sim.h"

#define IRQ_TICK 1

static volatile uint32_t counter;
static int driver_busy;
static int reenter_fault;

static void bump_unsafe(void) {
    /* Emulate lost update: read, pretend IRQ runs, write stale value. */
    uint32_t local = counter;
    sim_irq_pend(IRQ_TICK);
    sim_irq_dispatch();
    counter = local + 1; /* clobbers ISR update */
}

static void bump_safe(void) {
    sim_critical_enter();
    uint32_t local = counter;
    /* IRQ pended but masked by critical section. */
    sim_irq_pend(IRQ_TICK);
    sim_irq_dispatch(); /* no-op while critical */
    counter = local + 1;
    sim_critical_exit();
    sim_irq_dispatch(); /* now ISR runs */
}

static void tick_isr(void) {
    if (driver_busy) {
        reenter_fault = 1;
        return;
    }
    counter++;
}

static void driver_work(void) {
    driver_busy = 1;
    /* If ISR fires here and calls into same driver, boom. */
    sim_irq_pend(IRQ_TICK);
    sim_irq_dispatch();
    driver_busy = 0;
}

int main(void) {
    sim_reset_all();
    sim_irq_register(IRQ_TICK, tick_isr);
    sim_irq_enable(IRQ_TICK);

    counter = 0;
    bump_unsafe();
    assert(counter == 1); /* lost the ISR's +1 */

    counter = 0;
    bump_safe();
    assert(counter == 2); /* main +1 then ISR +1 */

    reenter_fault = 0;
    driver_work();
    assert(reenter_fault == 1);
    puts("03-02 OK");
    return 0;
}
