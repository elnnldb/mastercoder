/*
 * Lab 05-02 — UART overrun & framing
 *
 * WHY: Ignoring overrun silently corrupts protocols; framing errors mean line noise / baud mismatch.
 *
 * WORKED EXAMPLE: fill RX beyond capacity; count overruns; sticky framing flag.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdint.h>
#include <stdio.h>
#include "sim/sim.h"

int main(void) {
    sim_reset_all();
    uint8_t junk[SIM_UART_RING + 8];
    for (size_t i = 0; i < sizeof(junk); i++) {
        junk[i] = (uint8_t)i;
    }
    assert(sim_uart_inject_rx(junk, sizeof(junk)) != 0);
    assert(sim_uart_rx_overruns() >= 1);
    assert(sim_uart0.rx.count == SIM_UART_RING);

    sim_uart_set_framing_error();
    assert(sim_uart_framing_errors() == 1);
    sim_uart_clear_errors();
    assert(sim_uart_rx_overruns() == 0);
    assert(sim_uart_framing_errors() == 0);
    puts("05-02 OK");
    return 0;
}
