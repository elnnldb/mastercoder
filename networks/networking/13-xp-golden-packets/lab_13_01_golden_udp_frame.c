/*
 * Lab 13-01 — Golden UDP frame check
 *
 * WHY: XP: table-driven golden vectors for a self-made UDP datagram.
 *
 * WORKED EXAMPLE: Assert sport/dport/len against fixtures.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdint.h>
#include <stdio.h>

typedef struct { uint16_t sport, dport, len; } udp_t;
uint16_t be16(const uint8_t *p) { return (uint16_t)((p[0]<<8)|p[1]); }

int parse_udp(const uint8_t *p, size_t n, udp_t *o) {
    if (n < 8) return -1;
    o->sport = be16(p); o->dport = be16(p+2); o->len = be16(p+4);
    return o->len >= 8 ? 0 : -1;
}

typedef struct { const uint8_t *bytes; size_t n; uint16_t sport, dport, len; int ok; } case_t;

int main(void) {
    static const uint8_t a[] = {0x00,0x35,0x00,0x35,0x00,0x08,0x00,0x00};
    static const uint8_t b[] = {0x00,0x35};
    case_t cases[] = {
        {a, sizeof a, 53, 53, 8, 1},
        {b, sizeof b, 0, 0, 0, 0},
    };
    for (size_t i = 0; i < sizeof cases / sizeof cases[0]; i++) {
        udp_t v;
        int r = parse_udp(cases[i].bytes, cases[i].n, &v);
        if (cases[i].ok) {
            assert(r == 0);
            assert(v.sport == cases[i].sport && v.dport == cases[i].dport && v.len == cases[i].len);
        } else {
            assert(r != 0);
        }
    }
    puts("13-01 OK");
    return 0;
}
