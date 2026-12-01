/*
 * Lab 01-01 — Read-modify-write bit set/clear/toggle
 *
 * WHY: Nearly every bare-metal driver is RMW on shared control registers.
 *
 * WORKED EXAMPLE: enable bits without clobbering neighbors; toggle a pin bit.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdint.h>
#include <stdio.h>
#include "sim/sim.h"

#define REG_GPIO 1
#define PIN0 (1u << 0)
#define PIN3 (1u << 3)
#define PIN7 (1u << 7)

void gpio_set(uint32_t mask) {
    uint32_t v = sim_mmio_read(REG_GPIO);
    sim_mmio_write(REG_GPIO, v | mask);
}

void gpio_clear(uint32_t mask) {
    uint32_t v = sim_mmio_read(REG_GPIO);
    sim_mmio_write(REG_GPIO, v & ~mask);
}

void gpio_toggle(uint32_t mask) {
    uint32_t v = sim_mmio_read(REG_GPIO);
    sim_mmio_write(REG_GPIO, v ^ mask);
}

int main(void) {
    sim_reset_all();
    sim_mmio_write(REG_GPIO, PIN3); /* neighbor must survive */
    gpio_set(PIN0 | PIN7);
    assert(sim_mmio_read(REG_GPIO) == (PIN0 | PIN3 | PIN7));
    gpio_clear(PIN0);
    assert(sim_mmio_read(REG_GPIO) == (PIN3 | PIN7));
    gpio_toggle(PIN3 | PIN7);
    assert(sim_mmio_read(REG_GPIO) == 0);
    gpio_toggle(PIN0);
    assert(sim_mmio_read(REG_GPIO) == PIN0);
    puts("01-01 OK");
    return 0;
}
