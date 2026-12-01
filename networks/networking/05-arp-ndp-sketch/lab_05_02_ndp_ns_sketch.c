/*
 * Lab 05-02 — NDP neighbor solicit sketch
 *
 * WHY: IPv6 NDP NS carries a target address — parse ICMPv6 type 135 payload.
 *
 * WORKED EXAMPLE: Validate type/code and target.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>

typedef struct {
    uint8_t type, code;
    uint8_t target[16];
} ndp_ns_t;

int parse_ndp_ns(const uint8_t *p, size_t n, ndp_ns_t *o) {
    if (n < 24) return -1; /* type+code+cksum+reserved+target */
    o->type = p[0];
    o->code = p[1];
    if (o->type != 135 || o->code != 0) return -1;
    memcpy(o->target, p + 8, 16);
    return 0;
}

int main(void) {
    uint8_t m[24];
    memset(m, 0, sizeof m);
    m[0] = 135;
    m[8] = 0xfe; m[9] = 0x80; m[23] = 0x01;
    ndp_ns_t v;
    assert(parse_ndp_ns(m, sizeof m, &v) == 0);
    assert(v.target[0] == 0xfe && v.target[15] == 0x01);
    m[0] = 136;
    assert(parse_ndp_ns(m, sizeof m, &v) != 0);
    puts("05-02 OK");
    return 0;
}
