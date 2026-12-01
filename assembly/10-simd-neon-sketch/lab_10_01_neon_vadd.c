/*
 * Lab 10-01 — NEON 4x float vector add
 */
#include <assert.h>
#include <stdio.h>

void asm_neon_vadd4(float *dst, const float *a, const float *b);

int main(void) {
    float a[4] = {1, 2, 3, 4};
    float b[4] = {10, 20, 30, 40};
    float d[4] = {0};
    asm_neon_vadd4(d, a, b);
    assert(d[0] == 11 && d[1] == 22 && d[2] == 33 && d[3] == 44);
    puts("10-01 OK");
    return 0;
}
