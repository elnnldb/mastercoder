/*
 * Lab 04-01 — Longest-prefix match
 *
 * WHY: Forwarding picks the most specific matching prefix.
 *
 * WORKED EXAMPLE: Match IPv4 against CIDR routes.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdint.h>
#include <stdio.h>

typedef struct { uint32_t net; uint8_t plen; int nh; } route_t;

static uint32_t mask(uint8_t plen) {
    return plen == 0 ? 0u : (~0u << (32 - plen));
}

int lpm(uint32_t addr, const route_t *r, int n) {
    int best = -1, best_len = -1;
    for (int i = 0; i < n; i++) {
        if ((addr & mask(r[i].plen)) == (r[i].net & mask(r[i].plen))) {
            if ((int)r[i].plen > best_len) {
                best_len = r[i].plen;
                best = r[i].nh;
            }
        }
    }
    return best;
}

int main(void) {
    route_t tbl[] = {
        {0x0A000000u, 8, 1},
        {0x0A010000u, 16, 2},
        {0x0A010200u, 24, 3},
        {0x00000000u, 0, 9},
    };
    assert(lpm(0x0A0102AAu, tbl, 4) == 3);
    assert(lpm(0x0A01FFFFu, tbl, 4) == 2);
    assert(lpm(0x0A020001u, tbl, 4) == 1);
    assert(lpm(0xC0A80001u, tbl, 4) == 9);
    puts("04-01 OK");
    return 0;
}
