/*
 * Lab 07-01 — DMA buffer ownership handoff
 *
 * WHY: Writing a buffer while DMA reads it causes silent corruption.
 *
 * WORKED EXAMPLE: states IDLE/ACTIVE/DONE; CPU write forbidden while ACTIVE.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>
#include "sim/sim.h"

typedef enum { DMA_IDLE, DMA_ACTIVE, DMA_DONE } dma_state_t;

typedef struct {
    dma_state_t state;
    uint8_t *buf;
    size_t len;
    size_t pos;
} dma_chan_t;

static dma_chan_t ch;
static uint8_t mem[32];

int dma_start(uint8_t *buf, size_t len) {
    if (ch.state == DMA_ACTIVE) {
        return -1;
    }
    ch.buf = buf;
    ch.len = len;
    ch.pos = 0;
    ch.state = DMA_ACTIVE;
    return 0;
}

int dma_cpu_write(size_t off, uint8_t v) {
    /* WHY: ownership — CPU must not mutate while hardware owns the buffer. */
    if (ch.state == DMA_ACTIVE) {
        return -1;
    }
    if (off >= sizeof(mem)) {
        return -1;
    }
    mem[off] = v;
    return 0;
}

void dma_hw_step(size_t n) {
    if (ch.state != DMA_ACTIVE) {
        return;
    }
    while (n-- && ch.pos < ch.len) {
        ch.buf[ch.pos] = (uint8_t)(0xA0 + ch.pos); /* fake peripheral fill */
        ch.pos++;
    }
    if (ch.pos >= ch.len) {
        ch.state = DMA_DONE;
    }
}

dma_state_t dma_state(void) {
    return ch.state;
}

void dma_ack(void) {
    if (ch.state == DMA_DONE) {
        ch.state = DMA_IDLE;
    }
}

int main(void) {
    sim_reset_all();
    memset(mem, 0, sizeof(mem));
    ch.state = DMA_IDLE;
    assert(dma_cpu_write(0, 0x11) == 0);
    assert(dma_start(mem, 4) == 0);
    assert(dma_cpu_write(1, 0x22) == -1); /* owned by DMA */
    dma_hw_step(2);
    assert(dma_state() == DMA_ACTIVE);
    dma_hw_step(2);
    assert(dma_state() == DMA_DONE);
    assert(mem[0] == 0xA0 && mem[3] == 0xA3);
    dma_ack();
    assert(dma_state() == DMA_IDLE);
    assert(dma_cpu_write(1, 0x22) == 0);
    puts("07-01 OK");
    return 0;
}
