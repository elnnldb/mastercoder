/*
 * Lab 04-01 — MQTT fixed header
 *
 * WHY: type/flags byte + remaining length (varint base-128).
 *
 * WORKED EXAMPLE: PUBLISH type=3, remaining length=10.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdint.h>
#include <stdio.h>

typedef struct {
    uint8_t type;
    uint8_t flags;
    uint32_t remaining;
    size_t hdr_bytes;
} mqtt_fh_t;

static int decode_remaining(const uint8_t *p, size_t n, uint32_t *out, size_t *used) {
    uint32_t mul = 1, value = 0;
    size_t i = 0;
    for (;;) {
        if (i >= n || i >= 4) return -1;
        uint8_t b = p[i++];
        value += (uint32_t)(b & 0x7Fu) * mul;
        if ((b & 0x80u) == 0) break;
        mul *= 128;
    }
    *out = value;
    *used = i;
    return 0;
}

static int parse_fixed(const uint8_t *p, size_t n, mqtt_fh_t *o) {
    if (n < 2) return -1;
    o->type = p[0] >> 4;
    o->flags = p[0] & 0x0Fu;
    size_t used = 0;
    if (decode_remaining(p + 1, n - 1, &o->remaining, &used) < 0) return -1;
    o->hdr_bytes = 1 + used;
    return 0;
}

int main(void) {
    uint8_t pkt[] = {0x30, 0x0A}; /* PUBLISH, rem=10 */
    mqtt_fh_t h;
    assert(parse_fixed(pkt, sizeof pkt, &h) == 0);
    assert(h.type == 3 && h.remaining == 10 && h.hdr_bytes == 2);
    uint8_t longrem[] = {0x30, 0x80, 0x01}; /* rem=128 */
    assert(parse_fixed(longrem, sizeof longrem, &h) == 0);
    assert(h.remaining == 128 && h.hdr_bytes == 3);
    puts("04-01 OK");
    return 0;
}
