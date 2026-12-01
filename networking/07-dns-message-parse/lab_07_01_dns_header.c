/*
 * Lab 07-01 — DNS header parse
 *
 * WHY: DNS messages start with 12-byte header — parse IDs and counts.
 *
 * WORKED EXAMPLE: Extract qr/opcode/rcode and qdcount.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>

typedef struct {
    uint16_t id, flags, qd, an, ns, ar;
} dns_hdr_t;

uint16_t be16(const uint8_t *p) { return (uint16_t)((p[0] << 8) | p[1]); }

int parse_dns_hdr(const uint8_t *p, size_t n, dns_hdr_t *o) {
    if (n < 12) return -1;
    o->id = be16(p);
    o->flags = be16(p + 2);
    o->qd = be16(p + 4);
    o->an = be16(p + 6);
    o->ns = be16(p + 8);
    o->ar = be16(p + 10);
    return 0;
}

int dns_qr(uint16_t f) { return (f >> 15) & 1; }
int dns_rcode(uint16_t f) { return f & 0xF; }

int main(void) {
    uint8_t h[12] = {
        0x12,0x34, 0x81,0x80, 0x00,0x01, 0x00,0x01, 0x00,0x00, 0x00,0x00
    };
    dns_hdr_t v;
    assert(parse_dns_hdr(h, sizeof h, &v) == 0);
    assert(v.id == 0x1234 && v.qd == 1 && v.an == 1);
    assert(dns_qr(v.flags) == 1);
    assert(dns_rcode(v.flags) == 0);
    puts("07-01 OK");
    return 0;
}
