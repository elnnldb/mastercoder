/*
 * Lab 02-01 — HTTP/2 frame header parse
 *
 * WHY: 9-byte header: length(24) type flags stream_id(31).
 *
 * WORKED EXAMPLE: DATA frame length 4, stream 1.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>

typedef struct {
    uint32_t length;
    uint8_t type;
    uint8_t flags;
    uint32_t stream_id;
} h2_hdr_t;

static int parse_h2_hdr(const uint8_t *p, size_t n, h2_hdr_t *o) {
    if (n < 9) return -1;
    o->length = ((uint32_t)p[0] << 16) | ((uint32_t)p[1] << 8) | p[2];
    o->type = p[3];
    o->flags = p[4];
    o->stream_id = (((uint32_t)p[5] & 0x7Fu) << 24) | ((uint32_t)p[6] << 16) |
                   ((uint32_t)p[7] << 8) | p[8];
    return 0;
}

int main(void) {
    uint8_t f[9] = {0, 0, 4, 0 /*DATA*/, 0, 0, 0, 0, 1};
    h2_hdr_t h;
    assert(parse_h2_hdr(f, 9, &h) == 0);
    assert(h.length == 4 && h.type == 0 && h.stream_id == 1);
    assert(parse_h2_hdr(f, 8, &h) < 0);
    puts("02-01 OK");
    return 0;
}
