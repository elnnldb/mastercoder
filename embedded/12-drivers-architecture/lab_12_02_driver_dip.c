/*
 * Lab 12-02 — Dependency inversion for drivers
 *
 * WHY: Driver tests must not require silicon; inject a bus port.
 *
 * WORKED EXAMPLE: sensor_driver depends on i2c_port_t vtable; sim backend.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>
#include "sim/sim.h"

typedef struct {
    int (*write_reg)(uint8_t addr, uint8_t reg, uint8_t val);
    int (*read_reg)(uint8_t addr, uint8_t reg, uint8_t *val);
} i2c_port_t;

static uint8_t fake_regs[256];

static int fake_write(uint8_t addr, uint8_t reg, uint8_t val) {
    (void)addr;
    fake_regs[reg] = val;
    return 0;
}

static int fake_read(uint8_t addr, uint8_t reg, uint8_t *val) {
    (void)addr;
    *val = fake_regs[reg];
    return 0;
}

int sensor_init(const i2c_port_t *bus, uint8_t addr) {
    return bus->write_reg(addr, 0x00, 0x01); /* bring-out-of-reset */
}

int sensor_read_whoami(const i2c_port_t *bus, uint8_t addr, uint8_t *id) {
    return bus->read_reg(addr, 0x0F, id);
}

int main(void) {
    sim_reset_all();
    memset(fake_regs, 0, sizeof(fake_regs));
    fake_regs[0x0F] = 0x69;
    i2c_port_t port = {fake_write, fake_read};
    assert(sensor_init(&port, 0x6A) == 0);
    assert(fake_regs[0x00] == 0x01);
    uint8_t id = 0;
    assert(sensor_read_whoami(&port, 0x6A, &id) == 0);
    assert(id == 0x69);
    puts("12-02 OK");
    return 0;
}
