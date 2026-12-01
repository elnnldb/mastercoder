/*
 * Lab 07-01 — Scalar vs SIMD width
 *
 * WHY: SIMD width divides trip count into vector iterations.
 *
 * WORKED EXAMPLE: n=15, width=4 → 3 vector iters + 3 scalar tail.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdio.h>

typedef struct { int vec_iters; int tail; } Split;

Split simd_split(int n, int width) {
    Split s;
    if (width <= 0) { s.vec_iters = 0; s.tail = n; return s; }
    s.vec_iters = n / width;
    s.tail = n % width;
    return s;
}

int main(void) {
    Split s = simd_split(15, 4);
    assert(s.vec_iters == 3 && s.tail == 3);
    s = simd_split(16, 4);
    assert(s.vec_iters == 4 && s.tail == 0);
    puts("07-01 OK");
    return 0;
}

