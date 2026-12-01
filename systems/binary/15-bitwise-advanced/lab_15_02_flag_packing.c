/*
 * Lab 15-02 — Dense flag / multi-field packing
 *
 * WHY: One word can hold version + type + flags for atomics and wire headers.
 *
 * WORKED EXAMPLE: pack/unpack {ver:4, type:4, flags:8, seq:16}.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdint.h>
#include <stdio.h>

typedef struct {
    uint8_t ver;
    uint8_t type;
    uint8_t flags;
    uint16_t seq;
} hdr_fields_t;

/* Layout: [31:28]=ver [27:24]=type [23:16]=flags [15:0]=seq */
static uint32_t pack_hdr(hdr_fields_t f) {
    return ((uint32_t)(f.ver & 0x0Fu) << 28) | ((uint32_t)(f.type & 0x0Fu) << 24) |
           ((uint32_t)f.flags << 16) | (uint32_t)f.seq;
}

static hdr_fields_t unpack_hdr(uint32_t w) {
    hdr_fields_t f;
    f.ver = (uint8_t)((w >> 28) & 0x0Fu);
    f.type = (uint8_t)((w >> 24) & 0x0Fu);
    f.flags = (uint8_t)((w >> 16) & 0xFFu);
    f.seq = (uint16_t)(w & 0xFFFFu);
    return f;
}

static int has_flag(uint8_t flags, uint8_t bit) { return (flags & bit) != 0; }

enum { F_ACK = 1u << 0, F_FIN = 1u << 1, F_RST = 1u << 2 };

int main(void) {
    hdr_fields_t in = {.ver = 1, .type = 3, .flags = (uint8_t)(F_ACK | F_FIN), .seq = 0xABCD};
    uint32_t w = pack_hdr(in);
    hdr_fields_t out = unpack_hdr(w);
    assert(out.ver == 1 && out.type == 3 && out.seq == 0xABCD);
    assert(has_flag(out.flags, F_ACK));
    assert(has_flag(out.flags, F_FIN));
    assert(!has_flag(out.flags, F_RST));

    /* Clear FIN via mask */
    out.flags = (uint8_t)(out.flags & (uint8_t)~F_FIN);
    assert(!has_flag(out.flags, F_FIN));

    puts("15-02 OK");
    return 0;
}
