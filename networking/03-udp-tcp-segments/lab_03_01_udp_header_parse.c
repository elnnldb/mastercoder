/*
 * Lab 03-01 — UDP header parse
 *
 * WHY: UDP is 8 bytes — ports and length from self-made buffer.
 *
 * WORKED EXAMPLE: Parse sport/dport/len.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>

typedef struct { uint16_t sport, dport, len; } udp_view_t;
uint16_t be16(const uint8_t *p) { return (uint16_t)((p[0] << 8) | p[1]); }

int parse_udp(const uint8_t *p, size_t n, udp_view_t *o) {
    if (n < 8) return -1;
    o->sport = be16(p);
    o->dport = be16(p + 2);
    o->len = be16(p + 4);
    if (o->len < 8) return -1;
    return 0;
}

int main(void) {
    uint8_t u[8] = {0x13,0xc4, 0x00,0x35, 0x00,0x0c, 0x00,0x00};
    udp_view_t v;
    assert(parse_udp(u, sizeof u, &v) == 0);
    assert(v.sport == 5060 && v.dport == 53 && v.len == 12);
    puts("03-01 OK");
    return 0;
}
