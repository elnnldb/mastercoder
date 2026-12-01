/*
 * Lab 13-02 — Fuzz harness sketch
 *
 * WHY: A harness feeds mutated bytes and requires no crash + error codes.
 *
 * WORKED EXAMPLE: mutate + ensure parser returns -1/0 only.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>

int parse_hdr(const uint8_t *p, size_t n) {
    if (n < 2) return -1;
    uint16_t len = (uint16_t)(p[0] | (p[1] << 8));
    if (2u + len != n) return -1;
    return 0;
}

uint8_t mutate(uint8_t x, unsigned salt) { return (uint8_t)(x ^ (uint8_t)salt); }

int main(void) {
    uint8_t base[] = {0x02, 0x00, 0xAA, 0xBB};
    assert(parse_hdr(base, 4) == 0);
    for (unsigned s = 0; s < 16; s++) {
        uint8_t buf[4];
        memcpy(buf, base, 4);
        buf[s % 4] = mutate(buf[s % 4], s + 1);
        int r = parse_hdr(buf, 4);
        assert(r == 0 || r == -1);
    }
    puts("13-02 OK");
    return 0;
}
