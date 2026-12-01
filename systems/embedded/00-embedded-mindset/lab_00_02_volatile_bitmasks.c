/*
 * Lab 00-02 — Volatile + bit masks vs bitfields
 *
 * WHY: Compilers may cache non-volatile reads; bitfield packing is ABI roulette.
 * Bare-metal drivers almost always use uint32_t masks.
 *
 * WORKED EXAMPLE: set/clear/toggle bits in simulated MMIO; compare mask vs bitfield hazard.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdint.h>
#include <stdio.h>
#include "sim/sim.h"

#define REG_CTRL 0
#define BIT_ENABLE (1u << 0)
#define BIT_IE     (1u << 1)
#define BIT_MODE   (1u << 2)

typedef struct {
    uint32_t enable : 1;
    uint32_t ie     : 1;
    uint32_t mode   : 1;
    uint32_t _pad   : 29;
} ctrl_bits_t;

void ctrl_enable_mask(void) {
    /* WHY: read-modify-write through volatile MMIO — each access is a real load/store. */
    uint32_t v = sim_mmio_read(REG_CTRL);
    v |= BIT_ENABLE | BIT_IE;
    sim_mmio_write(REG_CTRL, v);
}

void ctrl_clear_mode_mask(void) {
    uint32_t v = sim_mmio_read(REG_CTRL);
    v &= ~BIT_MODE;
    sim_mmio_write(REG_CTRL, v);
}

uint32_t ctrl_via_bitfield_roundtrip(uint32_t raw) {
    /* Teaching hazard: overlaying bitfields on a register word is not portable.
     * We still show a host-defined layout for contrast — prefer masks in drivers. */
    ctrl_bits_t b;
    *(uint32_t *)&b = raw; /* intentional type-pun for pedagogy on host */
    b.enable = 1;
    b.ie = 1;
    b.mode = 0;
    return *(uint32_t *)&b;
}

int poll_enable_volatile(void) {
    /* Without volatile on real MMIO, a tight poll may never re-read. */
    return sim_bit_test(&sim_mmio[REG_CTRL], BIT_ENABLE);
}

int main(void) {
    sim_reset_all();
    sim_mmio_write(REG_CTRL, BIT_MODE);
    ctrl_enable_mask();
    assert(sim_mmio_read(REG_CTRL) == (BIT_MODE | BIT_ENABLE | BIT_IE));
    ctrl_clear_mode_mask();
    assert(sim_mmio_read(REG_CTRL) == (BIT_ENABLE | BIT_IE));
    assert(poll_enable_volatile() == 1);
    uint32_t bf = ctrl_via_bitfield_roundtrip(0);
    assert((bf & 0x7u) == (BIT_ENABLE | BIT_IE));
    puts("00-02 OK");
    return 0;
}
