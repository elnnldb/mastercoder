/*
 * Lab 13-01 — Crash signature bucket
 *
 * WHY: Triage groups crashes by top frames signature.
 *
 * WORKED EXAMPLE: Hash first N PCs.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdint.h>
#include <stdio.h>

uint64_t sig_hash(const uint64_t *pcs, int n) {
    uint64_t h = 14695981039346656037ull;
    for (int i = 0; i < n; i++) {
        h ^= pcs[i];
        h *= 1099511628211ull;
    }
    return h;
}

int main(void) {
    uint64_t a[] = {0x1000, 0x2000, 0x3000};
    uint64_t b[] = {0x1000, 0x2000, 0x3000};
    uint64_t c[] = {0x1000, 0x2000, 0x4000};
    assert(sig_hash(a, 3) == sig_hash(b, 3));
    assert(sig_hash(a, 3) != sig_hash(c, 3));
    puts("13-01 OK");
    return 0;
}
