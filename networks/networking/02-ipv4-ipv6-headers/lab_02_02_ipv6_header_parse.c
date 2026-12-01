/*
 * Lab 02-02 — IPv6 header parse
 *
 * WHY: IPv6 fixed header is 40 bytes — parse version/nh/addresses.
 *
 * WORKED EXAMPLE: Extract next-header and compare 16-byte addrs.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>

typedef struct {
    uint8_t ver, nh;
    uint16_t payload_len;
    uint8_t src[16], dst[16];
} ipv6_view_t;

uint16_t be16(const uint8_t *p) { return (uint16_t)((p[0] << 8) | p[1]); }

int parse_ipv6(const uint8_t *p, size_t n, ipv6_view_t *o) {
    if (n < 40) return -1;
    o->ver = p[0] >> 4;
    if (o->ver != 6) return -1;
    o->payload_len = be16(p + 4);
    o->nh = p[6];
    memcpy(o->src, p + 8, 16);
    memcpy(o->dst, p + 24, 16);
    return 0;
}

int main(void) {
    uint8_t pkt[40];
    memset(pkt, 0, sizeof pkt);
    pkt[0] = 0x60;
    pkt[4] = 0x00; pkt[5] = 0x08;
    pkt[6] = 17;
    pkt[8] = 0x20; pkt[9] = 0x01;
    pkt[24] = 0x20; pkt[25] = 0x01; pkt[26] = 0x0d; pkt[27] = 0xb8;
    ipv6_view_t v;
    assert(parse_ipv6(pkt, sizeof pkt, &v) == 0);
    assert(v.ver == 6 && v.nh == 17 && v.payload_len == 8);
    assert(v.src[0] == 0x20 && v.dst[2] == 0x0d);
    puts("02-02 OK");
    return 0;
}
