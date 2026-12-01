/*
 * Lab 13-02 — Classify faulting address
 *
 * WHY: NULL vs low vs high vs mapped — first triage cut.
 *
 * WORKED EXAMPLE: Classify synthetic fault addresses.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdint.h>
#include <stdio.h>

typedef enum { FA_NULL, FA_LOW, FA_HIGH, FA_OTHER } fa_t;

fa_t classify(uint64_t addr) {
    if (addr == 0) return FA_NULL;
    if (addr < 0x1000) return FA_LOW;
    if (addr > 0x00007fffffffffffull) return FA_HIGH; /* sketch */
    return FA_OTHER;
}

int main(void) {
    assert(classify(0) == FA_NULL);
    assert(classify(0x42) == FA_LOW);
    assert(classify(0x400000) == FA_OTHER);
    assert(classify(0xffffffffffffffffull) == FA_HIGH);
    puts("13-02 OK");
    return 0;
}
