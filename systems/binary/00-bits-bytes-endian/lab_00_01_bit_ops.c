/*
 * Lab 00-01 — Bit ops and masks
 *
 * WHY: Binary work starts with masks, shifts, and bitfields you can draw.
 *
 * WORKED EXAMPLE: set/clear/toggle/test bits; nibble extract.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdint.h>
#include <stdio.h>

uint32_t set_bit(uint32_t v, unsigned i) { return v | (1u << i); }
uint32_t clear_bit(uint32_t v, unsigned i) { return v & ~(1u << i); }
uint32_t toggle_bit(uint32_t v, unsigned i) { return v ^ (1u << i); }
int test_bit(uint32_t v, unsigned i) { return (v >> i) & 1u; }
uint8_t hi_nibble(uint8_t v) { return (uint8_t)(v >> 4); }
uint8_t lo_nibble(uint8_t v) { return (uint8_t)(v & 0x0Fu); }

int main(void) {
    uint32_t v = 0;
    v = set_bit(v, 3);
    assert(test_bit(v, 3));
    v = toggle_bit(v, 3);
    assert(!test_bit(v, 3));
    v = toggle_bit(v, 3);
    assert(test_bit(v, 3));
    v = clear_bit(v, 3);
    assert(!test_bit(v, 3));
    assert(hi_nibble(0xAB) == 0x0A);
    assert(lo_nibble(0xAB) == 0x0B);
    puts("00-01 OK");
    return 0;
}
