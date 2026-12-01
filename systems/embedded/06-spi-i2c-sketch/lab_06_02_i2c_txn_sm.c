/*
 * Lab 06-02 — I2C transaction state machine (host-sim)
 *
 * WHY: Missing STOP leaves the bus hung; NACK must abort cleanly.
 *
 * WORKED EXAMPLE: write reg, read back; force fail_next → partial + NACK.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdint.h>
#include <stdio.h>
#include "sim/sim.h"

int i2c_write_reg(uint8_t addr, uint8_t reg, uint8_t val) {
    if (sim_i2c_start(addr, 0) != 0) {
        return -1;
    }
    uint8_t buf[2] = {reg, val};
    int w = sim_i2c_write(buf, 2);
    if (w != 2) {
        sim_i2c_stop();
        return -1;
    }
    return sim_i2c_stop();
}

int i2c_read_reg(uint8_t addr, uint8_t reg, uint8_t *val) {
    if (sim_i2c_start(addr, 0) != 0) {
        return -1;
    }
    if (sim_i2c_write(&reg, 1) != 1) {
        sim_i2c_stop();
        return -1;
    }
    if (sim_i2c_start(addr, 1) != 0) { /* repeated start sketch: reset path on sim */
        /* our sim requires STOP between — emulate with stop/start */
    }
    sim_i2c_stop();
    if (sim_i2c_start(addr, 1) != 0) {
        return -1;
    }
    if (sim_i2c_read(val, 1) != 1) {
        sim_i2c_stop();
        return -1;
    }
    return sim_i2c_stop();
}

int main(void) {
    sim_reset_all();
    assert(i2c_write_reg(0x50, 0x0A, 0x5C) == 0);
    assert(sim_i2c0.tx[0] == 0x0A && sim_i2c0.tx[1] == 0x5C);

    sim_bus_fail_next(&sim_i2c0);
    assert(i2c_write_reg(0x50, 0x01, 0x02) != 0);
    assert(sim_i2c0.nacks >= 1);
    assert(sim_i2c0.partial_writes >= 1);
    puts("06-02 OK");
    return 0;
}
