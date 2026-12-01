/*
 * Lab 08-02 — FNV-1a hash
 *
 * WHY: Fast non-crypto hashes for maps and fingerprints.
 *
 * WORKED EXAMPLE: hash bytes with FNV-1a 32.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdint.h>
#include <stdio.h>

uint32_t fnv1a32(const uint8_t *p, size_t n) {
    uint32_t h = 2166136261u;
    for (size_t i = 0; i < n; i++) {
        h ^= p[i];
        h *= 16777619u;
    }
    return h;
}

int main(void) {
    const char *a = "a";
    assert(fnv1a32((const uint8_t *)a, 1) == 0xE40C292Cu);
    assert(fnv1a32((const uint8_t *)"", 0) == 2166136261u);
    puts("08-02 OK");
    return 0;
}
