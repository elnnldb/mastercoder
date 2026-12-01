#ifndef MASTERCODER_SIM_MMIO_H
#define MASTERCODER_SIM_MMIO_H

#include <stddef.h>
#include <stdint.h>

#define SIM_MMIO_WORDS 64

/* Simulated peripheral register file — treat like real MMIO (volatile). */
extern volatile uint32_t sim_mmio[SIM_MMIO_WORDS];

/* Access-class tags for documentation / lab checks (not hardware-enforced). */
typedef enum {
    SIM_REG_RW = 0,
    SIM_REG_RO,
    SIM_REG_WO,
    SIM_REG_W1C /* write-1-to-clear */
} sim_reg_class_t;

extern sim_reg_class_t sim_mmio_class[SIM_MMIO_WORDS];

void sim_mmio_reset(void);
void sim_mmio_set_class(size_t idx, sim_reg_class_t cls);

/* Raw poke for test scaffolding (bypasses class semantics). */
void sim_mmio_poke(size_t idx, uint32_t val);

/* CPU-side accessors that honor RO / W1C semantics. */
uint32_t sim_mmio_read(size_t idx);
void sim_mmio_write(size_t idx, uint32_t val);

/* Classic bit helpers used everywhere in bare-metal drivers. */
static inline void sim_bit_set(volatile uint32_t *reg, uint32_t mask) {
    *reg |= mask;
}
static inline void sim_bit_clear(volatile uint32_t *reg, uint32_t mask) {
    *reg &= ~mask;
}
static inline void sim_bit_toggle(volatile uint32_t *reg, uint32_t mask) {
    *reg ^= mask;
}
static inline int sim_bit_test(volatile uint32_t *reg, uint32_t mask) {
    return (*reg & mask) != 0;
}

#endif /* MASTERCODER_SIM_MMIO_H */
