/*
 * Lab 07-01 — TLS record header
 *
 * WHY: type(1) + version(2) + length(2). Framing before crypto.
 *
 * WORKED EXAMPLE: ApplicationData, TLS1.2, length 5.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdint.h>
#include <stdio.h>

typedef struct {
    uint8_t type;
    uint16_t version;
    uint16_t length;
} tls_rec_t;

static int parse_tls_rec(const uint8_t *p, size_t n, tls_rec_t *o) {
    if (n < 5) return -1;
    o->type = p[0];
    o->version = (uint16_t)((p[1] << 8) | p[2]);
    o->length = (uint16_t)((p[3] << 8) | p[4]);
    if (o->length > 16384 + 2048) return -1; /* soft teaching cap */
    return 0;
}

int main(void) {
    uint8_t r[5] = {23, 0x03, 0x03, 0x00, 0x05};
    tls_rec_t h;
    assert(parse_tls_rec(r, 5, &h) == 0);
    assert(h.type == 23 && h.version == 0x0303 && h.length == 5);
    assert(parse_tls_rec(r, 4, &h) < 0);
    puts("07-01 OK");
    return 0;
}
