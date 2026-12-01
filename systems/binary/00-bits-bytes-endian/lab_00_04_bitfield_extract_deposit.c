/*
 * Lab 00-04 — Extract / deposit bitfields + flag packing
 *
 * WHY: Protocols and ISAs pack fields into words; extract/deposit avoid
 * fragile struct casts on the wire.
 *
 * WORKED EXAMPLE: 5-bit opcode + 11-bit imm in a 16-bit word; status flags.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdint.h>
#include <stdio.h>

/* Extract width bits starting at bit `lo` (lsb=0). */
static uint32_t extract(uint32_t v, unsigned lo, unsigned width) {
    if (width == 0 || width > 32) return 0;
    uint32_t mask = (width == 32) ? UINT32_MAX : ((1u << width) - 1u);
    return (v >> lo) & mask;
}

/* Deposit `field` of `width` bits into `v` at bit `lo`. */
static uint32_t deposit(uint32_t v, unsigned lo, unsigned width, uint32_t field) {
    if (width == 0 || width > 32) return v;
    uint32_t mask = (width == 32) ? UINT32_MAX : ((1u << width) - 1u);
    field &= mask;
    v &= ~(mask << lo);
    return v | (field << lo);
}

enum {
    FLAG_READY = 1u << 0,
    FLAG_ERROR = 1u << 1,
    FLAG_BUSY = 1u << 2,
};

static uint8_t pack_flags(int ready, int error, int busy) {
    uint8_t f = 0;
    if (ready) f |= (uint8_t)FLAG_READY;
    if (error) f |= (uint8_t)FLAG_ERROR;
    if (busy) f |= (uint8_t)FLAG_BUSY;
    return f;
}

int main(void) {
    /* opcode[15:11]=0x1A (5 bits), imm[10:0]=0x7FF */
    uint16_t w = 0;
    w = (uint16_t)deposit(w, 0, 11, 0x7FF);
    w = (uint16_t)deposit(w, 11, 5, 0x1A);
    assert(extract(w, 11, 5) == 0x1A);
    assert(extract(w, 0, 11) == 0x7FF);

    uint8_t f = pack_flags(1, 0, 1);
    assert(f == (FLAG_READY | FLAG_BUSY));
    assert((f & FLAG_ERROR) == 0);

    puts("00-04 OK");
    return 0;
}
