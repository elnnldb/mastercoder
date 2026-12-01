/*
 * Lab 00-01 — Length-prefix framing
 *
 * WHY: Most binary protocols are [u32be len][payload]. Bounds prevent DoS.
 *
 * WORKED EXAMPLE: encode/decode a 4-byte payload with max=64.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>

#define MAX_FRAME 64

static uint32_t be32(const uint8_t *p) {
    return ((uint32_t)p[0] << 24) | ((uint32_t)p[1] << 16) |
           ((uint32_t)p[2] << 8) | (uint32_t)p[3];
}

static void put_be32(uint8_t *p, uint32_t v) {
    p[0] = (uint8_t)(v >> 24);
    p[1] = (uint8_t)(v >> 16);
    p[2] = (uint8_t)(v >> 8);
    p[3] = (uint8_t)v;
}

/* Returns payload length, or -1 on truncate / oversize. */
static int decode_frame(const uint8_t *buf, size_t n, const uint8_t **payload) {
    if (n < 4) return -1;
    uint32_t len = be32(buf);
    if (len > MAX_FRAME) return -1;
    if (n < 4 + len) return -1;
    *payload = buf + 4;
    return (int)len;
}

int main(void) {
    uint8_t wire[16];
    const char *msg = "ping";
    put_be32(wire, 4);
    memcpy(wire + 4, msg, 4);

    const uint8_t *pl = NULL;
    assert(decode_frame(wire, 8, &pl) == 4);
    assert(memcmp(pl, "ping", 4) == 0);
    assert(decode_frame(wire, 3, &pl) < 0);

    put_be32(wire, 100); /* oversize */
    assert(decode_frame(wire, sizeof wire, &pl) < 0);

    puts("00-01 OK");
    return 0;
}
