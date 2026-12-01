/*
 * Lab 09-01 — AMQP 0-9-1 frame header
 *
 * WHY: type(1) + channel(2) + size(4) + payload + frame-end 0xCE.
 *
 * WORKED EXAMPLE: method frame, channel 1, size 4, end 0xCE.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdint.h>
#include <stdio.h>

typedef struct {
    uint8_t type;
    uint16_t channel;
    uint32_t size;
} amqp_hdr_t;

static int parse_amqp_hdr(const uint8_t *p, size_t n, amqp_hdr_t *o) {
    if (n < 7) return -1;
    o->type = p[0];
    o->channel = (uint16_t)((p[1] << 8) | p[2]);
    o->size = ((uint32_t)p[3] << 24) | ((uint32_t)p[4] << 16) |
              ((uint32_t)p[5] << 8) | p[6];
    return 0;
}

static int check_frame_end(const uint8_t *p, size_t n, uint32_t size) {
    size_t end_off = 7 + size;
    if (n <= end_off) return -1;
    return p[end_off] == 0xCE ? 0 : -1;
}

int main(void) {
    uint8_t f[] = {1, 0, 1, 0, 0, 0, 4, 0, 0, 0, 0, 0xCE};
    amqp_hdr_t h;
    assert(parse_amqp_hdr(f, sizeof f, &h) == 0);
    assert(h.type == 1 && h.channel == 1 && h.size == 4);
    assert(check_frame_end(f, sizeof f, h.size) == 0);
    f[11] = 0x00;
    assert(check_frame_end(f, sizeof f, h.size) < 0);
    puts("09-01 OK");
    return 0;
}
