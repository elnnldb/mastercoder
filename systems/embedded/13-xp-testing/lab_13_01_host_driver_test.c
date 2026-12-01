/*
 * Lab 13-01 — Host unit test of driver
 *
 * WHY: CI on laptops catches register math bugs before flashing boards.
 *
 * WORKED EXAMPLE: table-driven tests for a baud divisor helper + UART write.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdint.h>
#include <stdio.h>
#include "sim/sim.h"

uint32_t baud_div(uint32_t pclk, uint32_t baud) {
    /* WHY: integer divisor; document rounding policy (floor here). */
    return pclk / baud;
}

typedef struct {
    uint32_t pclk;
    uint32_t baud;
    uint32_t want;
} case_t;

int main(void) {
    sim_reset_all();
    static const case_t table[] = {
        {16000000u, 115200u, 138u},
        {8000000u, 9600u, 833u},
        {48000000u, 1000000u, 48u},
    };
    for (size_t i = 0; i < sizeof(table) / sizeof(table[0]); i++) {
        assert(baud_div(table[i].pclk, table[i].baud) == table[i].want);
    }
    assert(sim_uart_write((const uint8_t *)"T", 1) == 1);
    uint8_t c = 0;
    assert(sim_uart_capture_tx(&c, 1) == 1 && c == 'T');
    puts("13-01 OK");
    return 0;
}
