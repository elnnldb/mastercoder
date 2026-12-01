/*
 * Lab 01-01 — Ethernet header parse
 *
 * WHY: L2 starts with 6+6+2 — parse dst/src/type from a buffer you built.
 *
 * WORKED EXAMPLE: Extract MAC + EtherType from self-made bytes.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>

typedef struct {
    uint8_t dst[6];
    uint8_t src[6];
    uint16_t etype;
} eth_hdr_t;

uint16_t be16(const uint8_t *p) { return (uint16_t)((p[0] << 8) | p[1]); }

int parse_eth(const uint8_t *p, size_t n, eth_hdr_t *o) {
    if (n < 14) return -1;
    memcpy(o->dst, p, 6);
    memcpy(o->src, p + 6, 6);
    o->etype = be16(p + 12);
    return 0;
}

int main(void) {
    uint8_t f[14] = {
        0xff,0xff,0xff,0xff,0xff,0xff,
        0x02,0x00,0x00,0x00,0x00,0x01,
        0x08,0x00
    };
    eth_hdr_t h;
    assert(parse_eth(f, sizeof f, &h) == 0);
    assert(h.etype == 0x0800);
    assert(h.src[0] == 0x02 && h.src[5] == 0x01);
    assert(parse_eth(f, 10, &h) != 0);
    puts("01-01 OK");
    return 0;
}
