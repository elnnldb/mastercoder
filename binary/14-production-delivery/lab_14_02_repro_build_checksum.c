/*
 * Lab 14-02 — Reproducible build checksum
 *
 * WHY: Two builds of the same inputs must match a content hash.
 *
 * WORKED EXAMPLE: FNV over normalized bytes.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>

uint32_t artifact_hash(const uint8_t *p, size_t n) {
    uint32_t h = 2166136261u;
    for (size_t i = 0; i < n; i++) { h ^= p[i]; h *= 16777619u; }
    return h;
}

int repro_match(const uint8_t *a, size_t na, const uint8_t *b, size_t nb) {
    return na == nb && artifact_hash(a, na) == artifact_hash(b, nb);
}

int main(void) {
    uint8_t a[] = {1, 2, 3, 4};
    uint8_t b[] = {1, 2, 3, 4};
    uint8_t c[] = {1, 2, 3, 5};
    assert(repro_match(a, 4, b, 4));
    assert(!repro_match(a, 4, c, 4));
    puts("14-02 OK");
    return 0;
}
