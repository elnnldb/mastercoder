/*
 * Lab 10-01 — Entropy packing heuristic
 *
 * WHY: High entropy sections often mean compression/packing — detect, don't write packers.
 *
 * WORKED EXAMPLE: Shannon-ish score via byte hist.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <math.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>

double byte_entropy(const uint8_t *p, size_t n) {
    if (n == 0) return 0;
    unsigned hist[256]; memset(hist, 0, sizeof hist);
    for (size_t i = 0; i < n; i++) hist[p[i]]++;
    double H = 0;
    for (int i = 0; i < 256; i++) {
        if (!hist[i]) continue;
        double pr = (double)hist[i] / (double)n;
        H -= pr * log2(pr);
    }
    return H;
}

int packed_suspect(const uint8_t *p, size_t n) {
    return byte_entropy(p, n) > 7.5;
}

int main(void) {
    uint8_t low[64]; memset(low, 'A', sizeof low);
    assert(byte_entropy(low, sizeof low) < 1.0);
    assert(!packed_suspect(low, sizeof low));
    uint8_t high[256];
    for (int i = 0; i < 256; i++) high[i] = (uint8_t)i;
    assert(packed_suspect(high, sizeof high));
    puts("10-01 OK");
    return 0;
}
