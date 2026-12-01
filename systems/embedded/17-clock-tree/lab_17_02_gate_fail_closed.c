/*
 * Lab 17-02 — Peripheral clock gate fail-closed
 *
 * WHY: Enabling a peripheral without its gate is undefined on real silicon;
 * the host sim refuses so firmware learns the order: gate → enable.
 *
 * WORKED EXAMPLE: UART enable without gate fails; with gate succeeds; ungating
 * forces the peripheral off.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdio.h>
#include "sim/sim.h"

int main(void) {
    sim_reset_all();

    assert(!sim_clock_gate_is_on(SIM_CLK_PERIPH_UART0));
    assert(sim_clock_periph_enable(SIM_CLK_PERIPH_UART0) == -1);
    assert(!sim_clock_periph_is_enabled(SIM_CLK_PERIPH_UART0));

    assert(sim_clock_gate_enable(SIM_CLK_PERIPH_UART0) == 0);
    assert(sim_clock_periph_enable(SIM_CLK_PERIPH_UART0) == 0);
    assert(sim_clock_periph_is_enabled(SIM_CLK_PERIPH_UART0));

    assert(sim_clock_gate_disable(SIM_CLK_PERIPH_UART0) == 0);
    assert(!sim_clock_gate_is_on(SIM_CLK_PERIPH_UART0));
    assert(!sim_clock_periph_is_enabled(SIM_CLK_PERIPH_UART0));

    /* SPI path: gate then enable. */
    assert(sim_clock_gate_enable(SIM_CLK_PERIPH_SPI0) == 0);
    assert(sim_clock_periph_enable(SIM_CLK_PERIPH_SPI0) == 0);
    assert(sim_clock_periph_is_enabled(SIM_CLK_PERIPH_SPI0));

    puts("17-02 OK");
    return 0;
}
