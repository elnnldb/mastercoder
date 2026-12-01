/*
 * Lab 15-01 — Branchless select + SWAR sketches
 *
 * WHY: Avoid mispredicts; SWAR packs parallel byte ops into a word.
 *
 * WORKED EXAMPLE: abs via branchless; add parallel bytes with SWAR mask.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdint.h>
#include <stdio.h>

/* cond != 0 → a, else b. mask is 0 or all-ones. */
static uint32_t select_u32(int cond, uint32_t a, uint32_t b) {
    uint32_t mask = (uint32_t)-(cond != 0);
    return (mask & a) | (~mask & b);
}

static int32_t abs_branchless(int32_t x) {
    int32_t m = x >> 31; /* arithmetic: -1 if neg */
    return (x ^ m) - m;
}

/* Parallel saturating-ish byte increment: add 1 to each of 4 bytes. */
static uint32_t swar_inc_bytes(uint32_t v) {
    const uint32_t ones = 0x01010101u;
    return v + ones;
}

/* Average of two bytes without overflow using (a&b)+((a^b)>>1). */
static uint8_t avg_u8(uint8_t a, uint8_t b) {
    return (uint8_t)((a & b) + ((a ^ b) >> 1));
}

int main(void) {
    assert(select_u32(1, 10, 20) == 10);
    assert(select_u32(0, 10, 20) == 20);
    assert(abs_branchless(-5) == 5);
    assert(abs_branchless(7) == 7);
    assert(swar_inc_bytes(0x01020304u) == 0x02030405u);
    assert(avg_u8(10, 20) == 15);
    puts("15-01 OK");
    return 0;
}
