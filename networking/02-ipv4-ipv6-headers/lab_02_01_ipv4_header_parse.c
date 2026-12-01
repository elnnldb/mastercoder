/*
 * Lab 02-01 — IPv4 header parse
 *
 * WHY: Parse version/IHL/total length/proto/src/dst from bytes you assemble.
 *
 * WORKED EXAMPLE: Validate IHL and extract addresses.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>

typedef struct {
    uint8_t ver, ihl, proto;
    uint16_t total_len;
    uint32_t src, dst;
} ipv4_view_t;

uint16_t be16(const uint8_t *p) { return (uint16_t)((p[0] << 8) | p[1]); }
uint32_t be32(const uint8_t *p) {
    return ((uint32_t)p[0] << 24) | ((uint32_t)p[1] << 16) |
           ((uint32_t)p[2] << 8) | p[3];
}

int parse_ipv4(const uint8_t *p, size_t n, ipv4_view_t *o) {
    if (n < 20) return -1;
    o->ver = p[0] >> 4;
    o->ihl = p[0] & 0x0F;
    if (o->ver != 4 || o->ihl < 5) return -1;
    size_t hdr = (size_t)o->ihl * 4;
    if (n < hdr) return -1;
    o->total_len = be16(p + 2);
    o->proto = p[9];
    o->src = be32(p + 12);
    o->dst = be32(p + 16);
    return 0;
}

int main(void) {
    uint8_t pkt[20];
    memset(pkt, 0, sizeof pkt);
    pkt[0] = 0x45;
    pkt[2] = 0x00; pkt[3] = 0x28; /* 40 */
    pkt[9] = 17; /* UDP */
    pkt[12]=10; pkt[13]=0; pkt[14]=0; pkt[15]=1;
    pkt[16]=10; pkt[17]=0; pkt[18]=0; pkt[19]=2;
    ipv4_view_t v;
    assert(parse_ipv4(pkt, sizeof pkt, &v) == 0);
    assert(v.ver == 4 && v.ihl == 5 && v.proto == 17);
    assert(v.total_len == 40);
    assert(v.src == 0x0A000001u && v.dst == 0x0A000002u);
    puts("02-01 OK");
    return 0;
}
