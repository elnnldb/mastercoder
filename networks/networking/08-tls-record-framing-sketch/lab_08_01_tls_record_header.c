/*
 * Lab 08-01 — TLS record header parse
 *
 * WHY: TLS records are type+version+length — header parse only (no crypto).
 *
 * WORKED EXAMPLE: Validate content type and length bounds.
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

uint16_t be16(const uint8_t *p) { return (uint16_t)((p[0] << 8) | p[1]); }

int parse_tls_rec(const uint8_t *p, size_t n, tls_rec_t *o) {
    if (n < 5) return -1;
    o->type = p[0];
    o->version = be16(p + 1);
    o->length = be16(p + 3);
    if (o->type < 20 || o->type > 24) return -1;
    if (o->length > 16384 + 2048) return -1; /* max ciphertext sketch */
    if (n < 5u + o->length) return -1;
    return 0;
}

int main(void) {
    uint8_t r[5] = {0x17, 0x03, 0x03, 0x00, 0x00}; /* app_data, TLS1.2, len0 */
    tls_rec_t v;
    assert(parse_tls_rec(r, sizeof r, &v) == 0);
    assert(v.type == 23 && v.version == 0x0303 && v.length == 0);
    r[0] = 0xFF;
    assert(parse_tls_rec(r, sizeof r, &v) != 0);
    puts("08-01 OK");
    return 0;
}
