/*
 * Lab 09-02 — Strict-aliasing-safe type punning
 *
 * WHY: Casting incompatible pointers can be UB — memcpy through unsigned char is the portable escape hatch.
 *
 * WORKED EXAMPLE: load_f32_bits / store via memcpy.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>

/* Portable type pun: copy representation, do not cast pointers. */
uint32_t f32_to_bits(float f) {
    uint32_t u;
    memcpy(&u, &f, sizeof u);
    return u;
}

float bits_to_f32(uint32_t u) {
    float f;
    memcpy(&f, &u, sizeof f);
    return f;
}

/* Read little-endian u32 from a byte buffer without alignment UB. */
uint32_t load_u32le(const unsigned char *p) {
    uint32_t v;
    memcpy(&v, p, 4);
    /* If host is LE this is fine for the lab; for wire formats prefer explicit shifts. */
#if defined(__BYTE_ORDER__) && __BYTE_ORDER__ == __ORDER_BIG_ENDIAN__
    v = ((v & 0xffu) << 24) | ((v & 0xff00u) << 8) | ((v & 0xff0000u) >> 8) |
        ((v & 0xff000000u) >> 24);
#endif
    return v;
}

int main(void) {
    float one = 1.0f;
    uint32_t bits = f32_to_bits(one);
    assert(bits_to_f32(bits) == 1.0f);
    /* IEEE754 single 1.0 is 0x3f800000 */
    assert(bits == 0x3f800000u);

    unsigned char buf[4] = {0x01, 0x02, 0x03, 0x04};
    assert(load_u32le(buf) == 0x04030201u);

    puts("09-02 OK");
    return 0;
}
