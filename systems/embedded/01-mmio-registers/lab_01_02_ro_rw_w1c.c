/*
 * Lab 01-02 — RO vs RW vs W1C register classes
 *
 * WHY: Writing a status register the wrong way leaves IRQs stuck or clears the wrong flags.
 *
 * WORKED EXAMPLE: RO ignore, RW overwrite, W1C clear-by-1.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdint.h>
#include <stdio.h>
#include "sim/sim.h"

#define REG_STATUS 2  /* RO */
#define REG_CONFIG 3  /* RW */
#define REG_FLAGS  4  /* W1C */
#define F_TXDONE (1u << 0)
#define F_RXNE   (1u << 1)
#define F_ERR    (1u << 2)

void ack_flags(uint32_t which) {
    /* WHY: W1C — write ones only for flags you intend to clear. */
    sim_mmio_write(REG_FLAGS, which);
}

int main(void) {
    sim_reset_all();
    sim_mmio_set_class(REG_STATUS, SIM_REG_RO);
    sim_mmio_set_class(REG_CONFIG, SIM_REG_RW);
    sim_mmio_set_class(REG_FLAGS, SIM_REG_W1C);

    sim_mmio_poke(REG_STATUS, 0xA5A5A5A5u);
    sim_mmio_write(REG_STATUS, 0); /* must not stick */
    assert(sim_mmio_read(REG_STATUS) == 0xA5A5A5A5u);

    sim_mmio_write(REG_CONFIG, 0x11u);
    assert(sim_mmio_read(REG_CONFIG) == 0x11u);
    sim_mmio_write(REG_CONFIG, 0x22u);
    assert(sim_mmio_read(REG_CONFIG) == 0x22u);

    sim_mmio_poke(REG_FLAGS, F_TXDONE | F_RXNE | F_ERR);
    ack_flags(F_TXDONE | F_ERR); /* leave RXNE */
    assert(sim_mmio_read(REG_FLAGS) == F_RXNE);
    ack_flags(F_RXNE);
    assert(sim_mmio_read(REG_FLAGS) == 0);
    puts("01-02 OK");
    return 0;
}
