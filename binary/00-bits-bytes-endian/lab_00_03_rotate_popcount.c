/*
 * Lab 00-03 — Rotate, popcount, CLZ, endian swap via shifts
 *
 * WHY: Rotates and bit counts show up in hashes, CRCs, and ISA idioms.
 *
 * WORKED EXAMPLE: rotl/rotr of 0x80000001; popcount; bswap32 by shifts.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdint.h>
#include <stdio.h>

static uint32_t rotl32(uint32_t v, unsigned n) {
    n &= 31u;
    return (v << n) | (v >> ((32u - n) & 31u));
}

static uint32_t rotr32(uint32_t v, unsigned n) {
    n &= 31u;
    return (v >> n) | (v << ((32u - n) & 31u));
}

static unsigned popcount32(uint32_t v) {
    unsigned n = 0;
    while (v) {
        n += v & 1u;
        v >>= 1;
    }
    return n;
}

/* Count leading zeros; 32 for v==0. */
static unsigned clz32(uint32_t v) {
    if (v == 0) return 32;
    unsigned n = 0;
    if ((v & 0xFFFF0000u) == 0) {
        n += 16;
        v <<= 16;
    }
    if ((v & 0xFF000000u) == 0) {
        n += 8;
        v <<= 8;
    }
    if ((v & 0xF0000000u) == 0) {
        n += 4;
        v <<= 4;
    }
    if ((v & 0xC0000000u) == 0) {
        n += 2;
        v <<= 2;
    }
    if ((v & 0x80000000u) == 0) n += 1;
    return n;
}

static uint32_t bswap32(uint32_t v) {
    return ((v & 0x000000FFu) << 24) | ((v & 0x0000FF00u) << 8) |
           ((v & 0x00FF0000u) >> 8) | ((v & 0xFF000000u) >> 24);
}

int main(void) {
    assert(rotl32(0x80000001u, 1) == 0x00000003u);
    assert(rotr32(0x80000001u, 1) == 0xC0000000u);
    assert(popcount32(0xF0F0F0F0u) == 16);
    assert(clz32(0x00F00000u) == 8);
    assert(clz32(0) == 32);
    assert(bswap32(0x01020304u) == 0x04030201u);
    puts("00-03 OK");
    return 0;
}
