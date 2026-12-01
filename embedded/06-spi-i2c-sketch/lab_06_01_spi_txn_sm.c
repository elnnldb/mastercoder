/*
 * Lab 06-01 — SPI transaction state machine (host-sim)
 *
 * WHY: CS framing bugs corrupt multi-device buses; xfer must be atomic under CS.
 *
 * WORKED EXAMPLE: begin → xfer → end; device returns bitwise NOT of MOSI.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdint.h>
#include <stdio.h>
#include "sim/sim.h"

int spi_read_id(uint8_t *id) {
    uint8_t tx[2] = {0x9F, 0x00};
    uint8_t rx[2] = {0};
    if (sim_spi_begin(0) != 0) {
        return -1;
    }
    if (sim_spi_xfer(tx, rx, 2) != 2) {
        sim_spi_end();
        return -1;
    }
    sim_spi_end();
    *id = rx[1];
    return 0;
}

int main(void) {
    sim_reset_all();
    uint8_t id = 0;
    assert(spi_read_id(&id) == 0);
    /* Second byte TX was 0x00 → RX ~0x00 = 0xFF */
    assert(id == 0xFFu);
    assert(sim_spi0.state == SIM_BUS_IDLE);
    puts("06-01 OK");
    return 0;
}
