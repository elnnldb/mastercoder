/*
 * Lab 07-01 — Varint encode/decode
 *
 * WHY: Length-delimited formats lean on varints.
 *
 * WORKED EXAMPLE: round-trip several values.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdint.h>
#include <stdio.h>

size_t varint_encode(uint64_t v, uint8_t *out, size_t max) {
    size_t n = 0;
    while (v >= 0x80) {
        if (n >= max) return 0;
        out[n++] = (uint8_t)((v & 0x7F) | 0x80);
        v >>= 7;
    }
    if (n >= max) return 0;
    out[n++] = (uint8_t)v;
    return n;
}

int varint_decode(const uint8_t *p, size_t n, uint64_t *out, size_t *used) {
    uint64_t v = 0; unsigned shift = 0; size_t i = 0;
    while (i < n && shift < 64) {
        uint8_t b = p[i++];
        v |= (uint64_t)(b & 0x7F) << shift;
        if ((b & 0x80) == 0) { *out = v; *used = i; return 0; }
        shift += 7;
    }
    return -1;
}

int main(void) {
    uint8_t buf[10]; size_t used = 0; uint64_t v = 0;
    size_t n = varint_encode(300, buf, sizeof buf);
    assert(n == 2);
    assert(varint_decode(buf, n, &v, &used) == 0 && v == 300 && used == 2);
    n = varint_encode(0, buf, sizeof buf);
    assert(n == 1 && buf[0] == 0);
    puts("07-01 OK");
    return 0;
}
