/*
 * Lab 12-01 — ECMP 5-tuple hash
 *
 * WHY: Spread flows across next-hops with a stable hash.
 *
 * WORKED EXAMPLE: Hash 5-tuple mod N.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdint.h>
#include <stdio.h>

uint32_t flow_hash(uint32_t sip, uint32_t dip, uint16_t sp, uint16_t dp, uint8_t proto) {
    uint32_t h = sip ^ (dip * 0x9e3779b9u) ^ ((uint32_t)sp << 16) ^ dp ^ proto;
    h ^= h >> 16;
    h *= 0x7feb352du;
    h ^= h >> 15;
    return h;
}

int ecmp_pick(uint32_t h, int n) {
    if (n <= 0) return -1;
    return (int)(h % (uint32_t)n);
}

int main(void) {
    uint32_t h1 = flow_hash(1, 2, 3, 4, 6);
    uint32_t h2 = flow_hash(1, 2, 3, 4, 6);
    uint32_t h3 = flow_hash(1, 2, 3, 5, 6);
    assert(h1 == h2);
    assert(h1 != h3);
    assert(ecmp_pick(h1, 4) >= 0 && ecmp_pick(h1, 4) < 4);
    puts("12-01 OK");
    return 0;
}
