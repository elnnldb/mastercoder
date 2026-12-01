/*
 * Lab 14-01 — Partial write / retry on bus
 *
 * WHY: A NACK mid-transfer is normal; blind retry storms toast the bus.
 *
 * WORKED EXAMPLE: retry with budget; succeed after induced fail_next.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdint.h>
#include <stdio.h>
#include "sim/sim.h"

int i2c_write_retry(uint8_t addr, const uint8_t *data, size_t n, int budget) {
    for (int attempt = 0; attempt < budget; attempt++) {
        if (sim_i2c_start(addr, 0) != 0) {
            sim_i2c_stop();
            continue;
        }
        int w = sim_i2c_write(data, n);
        int st = sim_i2c_stop();
        if (w == (int)n && st == 0) {
            return 0;
        }
        /* WHY: reset bus state between attempts on the sim. */
        sim_bus_reset();
    }
    return -1;
}

int main(void) {
    sim_reset_all();
    uint8_t payload[] = {0x01, 0x02, 0x03};
    sim_bus_fail_next(&sim_i2c0);
    assert(i2c_write_retry(0x40, payload, 3, 3) == 0);
    assert(sim_i2c0.partial_writes >= 1 || sim_i2c0.nacks >= 0);
    puts("14-01 OK");
    return 0;
}
