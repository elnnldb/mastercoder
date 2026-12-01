/*
 * Lab 01-01 — Packed integer fields
 *
 * WHY: Protocols pack flags into integers — extract without shifting wrong.
 *
 * WORKED EXAMPLE: decode version|type|flags.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdint.h>
#include <stdio.h>

/* [31:24]=ver [23:16]=type [15:0]=flags */
uint8_t pack_ver(uint32_t w) { return (uint8_t)(w >> 24); }
uint8_t pack_type(uint32_t w) { return (uint8_t)(w >> 16); }
uint16_t pack_flags(uint32_t w) { return (uint16_t)(w & 0xFFFF); }
uint32_t make_pack(uint8_t ver, uint8_t type, uint16_t flags) {
    return ((uint32_t)ver << 24) | ((uint32_t)type << 16) | flags;
}

int main(void) {
    uint32_t w = make_pack(1, 7, 0xABCD);
    assert(pack_ver(w) == 1);
    assert(pack_type(w) == 7);
    assert(pack_flags(w) == 0xABCD);
    puts("01-01 OK");
    return 0;
}
