/*
 * Lab 00-02 — Endian loads
 *
 * WHY: Wire formats are endian contracts — host endianness is irrelevant if you decode explicitly.
 *
 * WORKED EXAMPLE: LE/BE u32 from bytes.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdint.h>
#include <stdio.h>

uint32_t load_le32(const uint8_t *p) {
    return (uint32_t)p[0] | ((uint32_t)p[1] << 8) | ((uint32_t)p[2] << 16) | ((uint32_t)p[3] << 24);
}
uint32_t load_be32(const uint8_t *p) {
    return ((uint32_t)p[0] << 24) | ((uint32_t)p[1] << 16) | ((uint32_t)p[2] << 8) | (uint32_t)p[3];
}

int main(void) {
    uint8_t b[] = {0x01, 0x02, 0x03, 0x04};
    assert(load_le32(b) == 0x04030201u);
    assert(load_be32(b) == 0x01020304u);
    puts("00-02 OK");
    return 0;
}
