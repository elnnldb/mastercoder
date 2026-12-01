/*
 * Lab 16-01 — Bounds-checked copy
 *
 * WHY: Unbounded copies are CVE factories — capacity is part of the API.
 *
 * WORKED EXAMPLE: secure_copy rejects overflow; truncating copy reports need.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>

/* Copy n bytes if n <= dst_cap. Return 0 or -1. */
int secure_copy(void *dst, size_t dst_cap, const void *src, size_t n) {
    if (n > dst_cap) {
        return -1;
    }
    if (n) {
        memcpy(dst, src, n);
    }
    return 0;
}

/* Multiply with overflow check for allocation sizes. */
int checked_mul_size(size_t a, size_t b, size_t *out) {
    if (a != 0 && b > SIZE_MAX / a) {
        return -1;
    }
    *out = a * b;
    return 0;
}

int main(void) {
    char dst[4];
    assert(secure_copy(dst, sizeof dst, "hi", 2) == 0);
    assert(dst[0] == 'h' && dst[1] == 'i');
    assert(secure_copy(dst, sizeof dst, "hello", 5) == -1);

    size_t n = 0;
    assert(checked_mul_size(1024, 1024, &n) == 0 && n == 1048576);
    assert(checked_mul_size(SIZE_MAX, 2, &n) == -1);

    puts("16-01 OK");
    return 0;
}
