/*
 * Lab 15-01 — Constant-time-ish compare
 *
 * WHY: Early-out memcmp on MACs leaks via timing.
 *
 * WORKED EXAMPLE: XOR-accumulate compare; equal lengths only.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdint.h>
#include <stdio.h>
#include "sim/sim.h"

int ct_memcmp(const uint8_t *a, const uint8_t *b, size_t n) {
    uint8_t diff = 0;
    for (size_t i = 0; i < n; i++) {
        diff |= (uint8_t)(a[i] ^ b[i]);
    }
    return diff; /* 0 == equal */
}

int main(void) {
    sim_reset_all();
    uint8_t a[] = {1, 2, 3, 4};
    uint8_t b[] = {1, 2, 3, 4};
    uint8_t c[] = {1, 2, 3, 5};
    assert(ct_memcmp(a, b, 4) == 0);
    assert(ct_memcmp(a, c, 4) != 0);
    /* NOTE: still not hardened against all microarch leaks — good default habit. */
    puts("15-01 OK");
    return 0;
}
