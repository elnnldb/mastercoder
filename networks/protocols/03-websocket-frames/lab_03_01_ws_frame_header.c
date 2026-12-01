/*
 * Lab 03-01 — WebSocket frame header
 *
 * WHY: FIN+opcode, MASK+len; extended length when len==126/127.
 *
 * WORKED EXAMPLE: unmasked text, len=5.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdint.h>
#include <stdio.h>

typedef struct {
    int fin;
    uint8_t opcode;
    int masked;
    uint64_t payload_len;
    size_t hdr_bytes;
} ws_hdr_t;

static int parse_ws_hdr(const uint8_t *p, size_t n, ws_hdr_t *o) {
    if (n < 2) return -1;
    o->fin = (p[0] >> 7) & 1;
    o->opcode = p[0] & 0x0Fu;
    o->masked = (p[1] >> 7) & 1;
    uint8_t len7 = p[1] & 0x7Fu;
    size_t off = 2;
    if (len7 < 126) {
        o->payload_len = len7;
    } else if (len7 == 126) {
        if (n < 4) return -1;
        o->payload_len = ((uint64_t)p[2] << 8) | p[3];
        off = 4;
    } else {
        return -1; /* skip 64-bit extended in this sketch */
    }
    if (o->masked) {
        if (n < off + 4) return -1;
        off += 4;
    }
    o->hdr_bytes = off;
    return 0;
}

int main(void) {
    uint8_t f[] = {0x81, 0x05}; /* FIN+text, unmasked len 5 */
    ws_hdr_t h;
    assert(parse_ws_hdr(f, sizeof f, &h) == 0);
    assert(h.fin && h.opcode == 0x1 && !h.masked && h.payload_len == 5);
    assert(h.hdr_bytes == 2);
    puts("03-01 OK");
    return 0;
}
