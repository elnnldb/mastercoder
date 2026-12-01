/*
 * Lab 10-01 — CoAP header parse
 *
 * WHY: Ver(2)|T(2)|TKL(4) + Code + MessageID — IoT app-layer UDP.
 *
 * WORKED EXAMPLE: ver=1, CON, tkl=0, GET code=1, mid=0x1234.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdint.h>
#include <stdio.h>

typedef struct {
    unsigned ver, type, tkl, code;
    uint16_t mid;
} coap_hdr_t;

static int parse_coap(const uint8_t *p, size_t n, coap_hdr_t *o) {
    if (n < 4) return -1;
    o->ver = p[0] >> 6;
    o->type = (p[0] >> 4) & 0x3u;
    o->tkl = p[0] & 0x0Fu;
    o->code = p[1];
    o->mid = (uint16_t)((p[2] << 8) | p[3]);
    if (o->ver != 1) return -1;
    if (o->tkl > 8) return -1;
    return 0;
}

int main(void) {
    /* ver1 CON tkl0 | GET=0.01 → code 1 | mid 0x1234 */
    uint8_t m[] = {0x40, 0x01, 0x12, 0x34};
    coap_hdr_t h;
    assert(parse_coap(m, 4, &h) == 0);
    assert(h.ver == 1 && h.type == 0 && h.tkl == 0 && h.code == 1 && h.mid == 0x1234);
    m[0] = 0x00; /* ver 0 */
    assert(parse_coap(m, 4, &h) < 0);
    puts("10-01 OK");
    return 0;
}
