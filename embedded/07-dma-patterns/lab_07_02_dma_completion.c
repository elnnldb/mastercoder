/*
 * Lab 07-02 — DMA completion flags (sim IRQ)
 *
 * WHY: Polling DONE in a tight loop wastes power; IRQ completion scales.
 *
 * WORKED EXAMPLE: DMA DONE pends IRQ; main clears W1C-style flag.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdint.h>
#include <stdio.h>
#include "sim/sim.h"

#define IRQ_DMA 5
#define REG_DMA_ISR 20
#define DMA_TCIF (1u << 0)

static volatile int dma_done_flag;

static void dma_isr(void) {
    uint32_t isr = sim_mmio_read(REG_DMA_ISR);
    if (isr & DMA_TCIF) {
        dma_done_flag = 1;
        sim_mmio_write(REG_DMA_ISR, DMA_TCIF); /* W1C ack */
    }
}

void dma_complete_pulse(void) {
    sim_mmio_poke(REG_DMA_ISR, DMA_TCIF);
    sim_irq_pend(IRQ_DMA);
    sim_irq_dispatch();
}

int main(void) {
    sim_reset_all();
    sim_mmio_set_class(REG_DMA_ISR, SIM_REG_W1C);
    dma_done_flag = 0;
    sim_irq_register(IRQ_DMA, dma_isr);
    sim_irq_enable(IRQ_DMA);
    dma_complete_pulse();
    assert(dma_done_flag == 1);
    assert(sim_mmio_read(REG_DMA_ISR) == 0);
    puts("07-02 OK");
    return 0;
}
