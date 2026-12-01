/*
 * Lab 06-01 — SSH binary packet length framing
 *
 * WHY: uint32 packet_length covers padding_length+payload+padding (not MAC).
 *
 * WORKED EXAMPLE: packet_length=8 with pad_len=3 → payload bytes = 4.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 *
 * Educational framing only — not crypto / not cracking.
 */

#include <assert.h>
#include <stdint.h>
#include <stdio.h>

static uint32_t be32(const uint8_t *p) {
    return ((uint32_t)p[0] << 24) | ((uint32_t)p[1] << 16) |
           ((uint32_t)p[2] << 8) | p[3];
}

/* payload_len = packet_length - 1 - padding_length */
static int payload_size(uint32_t packet_length, uint8_t padding_length) {
    if (packet_length < 1u + padding_length) return -1;
    return (int)(packet_length - 1u - padding_length);
}

int main(void) {
    uint8_t hdr[5] = {0, 0, 0, 8, 3}; /* plen=8, pad=3 */
    uint32_t plen = be32(hdr);
    assert(plen == 8);
    assert(payload_size(plen, hdr[4]) == 4);
    assert(payload_size(2, 5) < 0);
    puts("06-01 OK");
    return 0;
}
