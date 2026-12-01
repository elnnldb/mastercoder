/*
 * Lab 03-02 — Nested TLV
 *
 * WHY: Containers nest — recurse with remaining length.
 *
 * WORKED EXAMPLE: find leaf type inside container.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdint.h>
#include <stdio.h>

int tlv_find(const uint8_t *p, size_t n, uint8_t want, const uint8_t **out, uint8_t *olen) {
    size_t i = 0;
    while (i + 2 <= n) {
        uint8_t t = p[i], l = p[i + 1];
        if (i + 2 + l > n) return -1;
        if (t == want) { *out = p + i + 2; *olen = l; return 0; }
        if (t == 0xFF) { /* container */
            if (tlv_find(p + i + 2, l, want, out, olen) == 0) return 0;
        }
        i += 2u + l;
    }
    return -1;
}

int main(void) {
    uint8_t buf[] = {0xFF, 0x05, 0x01, 0x03, 0xAA, 0xBB, 0xCC};
    const uint8_t *v; uint8_t n = 0;
    assert(tlv_find(buf, sizeof buf, 0x01, &v, &n) == 0);
    assert(n == 3 && v[0] == 0xAA && v[2] == 0xCC);
    puts("03-02 OK");
    return 0;
}
