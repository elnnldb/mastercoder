/*
 * Lab 10-01 — Coalesced access sketch (host)
 *
 * WHY: Warp loads coalesce when threads hit consecutive addresses.
 *
 * WORKED EXAMPLE: stride-1 → 1 transaction; stride-32 → many.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>

#define WARP 32
#define SEGMENT 128 /* bytes teaching segment */

static int transactions_for_warp(int base, int stride, int elem_size) {
    uint8_t seen[256]; /* enough unique segments for teaching sizes */
    memset(seen, 0, sizeof seen);
    int count = 0;
    for (int lane = 0; lane < WARP; lane++) {
        int addr = base + lane * stride * elem_size;
        int seg = addr / SEGMENT;
        if (seg < 0 || seg >= (int)sizeof seen) return -1;
        if (!seen[seg]) {
            seen[seg] = 1;
            count++;
        }
    }
    return count;
}

int main(void) {
    assert(transactions_for_warp(0, 1, 4) == 1);
    assert(transactions_for_warp(0, 32, 4) >= 8);

    puts("10-01 OK");
    return 0;
}
