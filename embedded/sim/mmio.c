#include "mmio.h"
#include <string.h>

volatile uint32_t sim_mmio[SIM_MMIO_WORDS];
sim_reg_class_t sim_mmio_class[SIM_MMIO_WORDS];

void sim_mmio_reset(void) {
    memset((void *)sim_mmio, 0, sizeof(sim_mmio));
    for (size_t i = 0; i < SIM_MMIO_WORDS; i++) {
        sim_mmio_class[i] = SIM_REG_RW;
    }
}

void sim_mmio_set_class(size_t idx, sim_reg_class_t cls) {
    if (idx < SIM_MMIO_WORDS) {
        sim_mmio_class[idx] = cls;
    }
}

void sim_mmio_poke(size_t idx, uint32_t val) {
    if (idx < SIM_MMIO_WORDS) {
        sim_mmio[idx] = val;
    }
}

uint32_t sim_mmio_read(size_t idx) {
    if (idx >= SIM_MMIO_WORDS) {
        return 0;
    }
    /* WO reads typically return 0 or undefined — we return 0 for determinism. */
    if (sim_mmio_class[idx] == SIM_REG_WO) {
        return 0;
    }
    return sim_mmio[idx];
}

void sim_mmio_write(size_t idx, uint32_t val) {
    if (idx >= SIM_MMIO_WORDS) {
        return;
    }
    switch (sim_mmio_class[idx]) {
    case SIM_REG_RO:
        /* Ignore CPU writes to read-only status. */
        break;
    case SIM_REG_W1C:
        /* Writing 1 clears the corresponding bit; writing 0 is a no-op. */
        sim_mmio[idx] &= ~val;
        break;
    case SIM_REG_WO:
    case SIM_REG_RW:
    default:
        sim_mmio[idx] = val;
        break;
    }
}
