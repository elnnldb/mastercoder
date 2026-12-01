/*
 * Lab 09-01 — Warp execution sim (host)
 *
 * WHY: GPUs schedule warps (e.g. 32 threads). Divergence serializes lanes.
 *
 * WORKED EXAMPLE: half of warp diverges → 2 lockstep passes.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdint.h>
#include <stdio.h>

#define WARP 32
#define FULL UINT32_MAX /* 32 lanes → all bits set */

static unsigned active_lanes(uint32_t mask) {
    mask &= FULL;
    unsigned n = 0;
    while (mask) {
        n += mask & 1u;
        mask >>= 1;
    }
    return n;
}

static int divergent_passes(uint32_t then_mask) {
    then_mask &= FULL;
    uint32_t else_mask = FULL ^ then_mask;
    int passes = 0;
    if (then_mask) passes += 1;
    if (else_mask) passes += 1;
    return passes;
}

int main(void) {
    assert(divergent_passes(FULL) == 1);
    assert(divergent_passes(0) == 1); /* all else */

    uint32_t half = ((uint32_t)1u << (WARP / 2)) - 1u;
    assert(divergent_passes(half) == 2);
    assert(active_lanes(half) == 16);

    puts("09-01 OK");
    return 0;
}
