/*
 * Lab 05-01 — UART ring buffer TX/RX
 *
 * WHY: Without buffering, you drop bytes or busy-wait on every character.
 *
 * WORKED EXAMPLE: inject RX string; echo to TX; capture golden output.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>
#include "sim/sim.h"

size_t uart_echo_line(void) {
    uint8_t buf[SIM_UART_RING];
    size_t n = sim_uart_read(buf, sizeof(buf));
    return sim_uart_write(buf, n);
}

int main(void) {
    sim_reset_all();
    const char *msg = "PING";
    assert(sim_uart_inject_rx((const uint8_t *)msg, 4) == 0);
    assert(uart_echo_line() == 4);
    uint8_t out[8];
    size_t n = sim_uart_capture_tx(out, sizeof(out));
    assert(n == 4);
    assert(memcmp(out, "PING", 4) == 0);
    puts("05-01 OK");
    return 0;
}
