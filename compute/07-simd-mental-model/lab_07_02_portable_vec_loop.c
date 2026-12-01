/*
 * Lab 07-02 — Portable vec-shaped loop
 *
 * WHY: Write loops that map to SIMD: contiguous loads, independent lanes.
 *
 * WORKED EXAMPLE: saxpy-like: y[i] = a*x[i] + y[i] for i in chunks of 4 (scalar sim).
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdio.h>

void saxpy(float a, const float *x, float *y, int n) {
    int i = 0;
    for (; i + 4 <= n; i += 4) {
        y[i]     = a * x[i]     + y[i];
        y[i + 1] = a * x[i + 1] + y[i + 1];
        y[i + 2] = a * x[i + 2] + y[i + 2];
        y[i + 3] = a * x[i + 3] + y[i + 3];
    }
    for (; i < n; i++) y[i] = a * x[i] + y[i];
}

int main(void) {
    float x[5] = {1, 2, 3, 4, 5};
    float y[5] = {10, 10, 10, 10, 10};
    saxpy(2.0f, x, y, 5);
    assert(y[0] == 12 && y[4] == 20);
    puts("07-02 OK");
    return 0;
}

