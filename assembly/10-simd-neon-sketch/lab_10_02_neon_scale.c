/*
 * Lab 10-02 — NEON scale 4 floats by a scalar (bit pattern arg)
 */
#include <assert.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>

void asm_neon_scale4(float *dst, const float *src, uint32_t scale_bits);

static uint32_t fbits(float f) {
    uint32_t u;
    memcpy(&u, &f, 4);
    return u;
}

int main(void) {
    float s[4] = {1, 2, 3, 4};
    float d[4] = {0};
    asm_neon_scale4(d, s, fbits(2.0f));
    assert(d[0] == 2 && d[1] == 4 && d[2] == 6 && d[3] == 8);
    puts("10-02 OK");
    return 0;
}
