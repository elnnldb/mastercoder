/*
 * Lab 13-02 — Image checksum gate
 *
 * WHY: Refuse flashing when CRC mismatches the manifest.
 *
 * WORKED EXAMPLE: CRC-16/IBM-ish over bytes.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdint.h>
#include <stdio.h>
#include "sim/sim.h"

uint16_t crc16_ibm(const uint8_t *p, size_t n) {
    uint16_t crc = 0;
    for (size_t i = 0; i < n; i++) {
        crc ^= p[i];
        for (int b = 0; b < 8; b++)
            crc = (crc & 1) ? (uint16_t)((crc >> 1) ^ 0xA001) : (uint16_t)(crc >> 1);
    }
    return crc;
}

int accept_image(const uint8_t *img, size_t n, uint16_t expect) {
    return crc16_ibm(img, n) == expect;
}

int main(void) {
    sim_reset_all();
    uint8_t img[] = {0x01, 0x02, 0x03, 0x04};
    uint16_t c = crc16_ibm(img, sizeof img);
    assert(accept_image(img, sizeof img, c));
    assert(!accept_image(img, sizeof img, (uint16_t)(c ^ 0xFFFF)));
    puts("13-02 OK");
    return 0;
}
