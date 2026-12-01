/*
 * Lab 01-02 — Sign extension
 *
 * WHY: Narrow signed fields explode if you forget sign-extend.
 *
 * WORKED EXAMPLE: 12-bit signed → int32.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdint.h>
#include <stdio.h>

int32_t sext12(uint32_t raw) {
    raw &= 0xFFFu;
    if (raw & 0x800u) return (int32_t)(raw | ~0xFFFu);
    return (int32_t)raw;
}

int main(void) {
    assert(sext12(0x001) == 1);
    assert(sext12(0x7FF) == 2047);
    assert(sext12(0x800) == -2048);
    assert(sext12(0xFFF) == -1);
    puts("01-02 OK");
    return 0;
}
