/*
 * Lab 08-02 — TLS handshake type byte
 *
 * WHY: Inside a handshake record, first byte is msg type — parse only framing.
 *
 * WORKED EXAMPLE: Identify ClientHello vs Finished type codes.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdint.h>
#include <stdio.h>

typedef enum {
    HS_UNKNOWN = 0, HS_CLIENT_HELLO = 1, HS_SERVER_HELLO = 2,
    HS_FINISHED = 20
} hs_t;

hs_t hs_type(uint8_t b) {
    if (b == 1) return HS_CLIENT_HELLO;
    if (b == 2) return HS_SERVER_HELLO;
    if (b == 20) return HS_FINISHED;
    return HS_UNKNOWN;
}

int hs_len24(const uint8_t *p, size_t n, uint32_t *len) {
    if (n < 4) return -1;
    *len = ((uint32_t)p[1] << 16) | ((uint32_t)p[2] << 8) | p[3];
    return 0;
}

int main(void) {
    assert(hs_type(1) == HS_CLIENT_HELLO);
    assert(hs_type(20) == HS_FINISHED);
    uint8_t m[4] = {1, 0x00, 0x00, 0x2a};
    uint32_t len = 0;
    assert(hs_len24(m, sizeof m, &len) == 0 && len == 42);
    puts("08-02 OK");
    return 0;
}
