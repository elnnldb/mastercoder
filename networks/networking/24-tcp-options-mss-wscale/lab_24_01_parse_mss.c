/*
 * Lab 24-01 — parse mss
 *
 * WHY: Parse MSS option from bytes.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdio.h>
#include <stdint.h>
static int parse_mss(const uint8_t *opt, size_t n, uint16_t *mss) {
    if (n < 4) return -1;
    if (opt[0] != 2 || opt[1] != 4) return -1;
    *mss = (uint16_t)((opt[2] << 8) | opt[3]);
    return 0;
}
int main(void) {
    uint8_t o[] = {2,4,0x05,0xb4}; /* 1460 */
    uint16_t mss=0;
    assert(parse_mss(o, sizeof o, &mss) == 0);
    assert(mss == 1460);
    assert(parse_mss(o, 3, &mss) == -1);
    puts("24-01 OK");
    return 0;
}

