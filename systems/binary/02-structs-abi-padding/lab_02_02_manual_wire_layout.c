/*
 * Lab 02-02 — Manual wire layout
 *
 * WHY: Never cast structs onto packets — serialize field-by-field.
 *
 * WORKED EXAMPLE: encode/decode a record into bytes.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>

typedef struct { uint8_t id; uint16_t len; uint32_t value; } rec_t;

size_t encode_rec(const rec_t *r, uint8_t *out, size_t max) {
    if (max < 7) return 0;
    out[0] = r->id;
    out[1] = (uint8_t)(r->len & 0xFF);
    out[2] = (uint8_t)(r->len >> 8);
    out[3] = (uint8_t)(r->value);
    out[4] = (uint8_t)(r->value >> 8);
    out[5] = (uint8_t)(r->value >> 16);
    out[6] = (uint8_t)(r->value >> 24);
    return 7;
}

int decode_rec(const uint8_t *p, size_t n, rec_t *r) {
    if (n < 7) return -1;
    r->id = p[0];
    r->len = (uint16_t)(p[1] | (p[2] << 8));
    r->value = (uint32_t)p[3] | ((uint32_t)p[4] << 8) | ((uint32_t)p[5] << 16) | ((uint32_t)p[6] << 24);
    return 0;
}

int main(void) {
    rec_t in = {0x11, 0x1234, 0xAABBCCDDu};
    uint8_t buf[8];
    assert(encode_rec(&in, buf, sizeof buf) == 7);
    rec_t out;
    assert(decode_rec(buf, 7, &out) == 0);
    assert(out.id == in.id && out.len == in.len && out.value == in.value);
    puts("02-02 OK");
    return 0;
}
