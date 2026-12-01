/*
 * Lab 08-02 — Protobuf tag / wire type sketch
 *
 * WHY: tag = (field_number << 3) | wire_type. Wire type 2 = length-delim.
 *
 * WORKED EXAMPLE: field 1, wire type 2 → tag byte 0x0A.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdint.h>
#include <stdio.h>

static uint8_t make_tag(unsigned field, unsigned wire) {
    return (uint8_t)((field << 3) | (wire & 7u));
}

static void split_tag(uint8_t tag, unsigned *field, unsigned *wire) {
    *wire = tag & 7u;
    *field = tag >> 3;
}

int main(void) {
    uint8_t t = make_tag(1, 2);
    assert(t == 0x0A);
    unsigned f = 0, w = 0;
    split_tag(t, &f, &w);
    assert(f == 1 && w == 2);
    puts("08-02 OK");
    return 0;
}
