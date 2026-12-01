/*
 * Lab 22-01 — offset bytes
 *
 * WHY: Fragment offset is in 8-byte units.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdio.h>
#include <stdint.h>
static uint32_t offset_bytes(uint16_t frag_off_be_units) {
    return (uint32_t)frag_off_be_units * 8u;
}
int main(void) {
    assert(offset_bytes(0) == 0);
    assert(offset_bytes(185) == 1480);
    puts("22-01 OK");
    return 0;
}

