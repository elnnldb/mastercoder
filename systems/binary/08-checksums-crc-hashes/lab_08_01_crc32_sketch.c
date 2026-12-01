/*
 * Lab 08-01 — CRC32 sketch
 *
 * WHY: Integrity checks catch bit flips — implement a small CRC32.
 *
 * WORKED EXAMPLE: known vector '123456789'.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdint.h>
#include <stdio.h>

uint32_t crc32(const uint8_t *p, size_t n) {
    uint32_t crc = 0xFFFFFFFFu;
    for (size_t i = 0; i < n; i++) {
        crc ^= p[i];
        for (int b = 0; b < 8; b++)
            crc = (crc >> 1) ^ (0xEDB88320u & (uint32_t)-(int)(crc & 1u));
    }
    return ~crc;
}

int main(void) {
    const char *s = "123456789";
    assert(crc32((const uint8_t *)s, 9) == 0xCBF43926u);
    puts("08-01 OK");
    return 0;
}
