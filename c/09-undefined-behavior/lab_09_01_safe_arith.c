/*
 * Lab 09-01 — Safe arithmetic
 *
 * WHY: Signed overflow is UB — production code checks or uses unsigned/wider types.
 *
 * WORKED EXAMPLE: checked_mul_i32; abs_i32 without INT_MIN trap.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <limits.h>
#include <stdint.h>
#include <stdio.h>

/* Return 0 and write *out, or -1 on overflow. */
int checked_add_i32(int32_t a, int32_t b, int32_t *out) {
    if (b > 0 && a > INT32_MAX - b) {
        return -1;
    }
    if (b < 0 && a < INT32_MIN - b) {
        return -1;
    }
    *out = a + b;
    return 0;
}

int checked_mul_i32(int32_t a, int32_t b, int32_t *out) {
    if (a == 0 || b == 0) {
        *out = 0;
        return 0;
    }
    /* Use int64_t intermediate — defined for these ranges. */
    int64_t r = (int64_t)a * (int64_t)b;
    if (r > INT32_MAX || r < INT32_MIN) {
        return -1;
    }
    *out = (int32_t)r;
    return 0;
}

/* Negate safely; INT32_MIN has no positive counterpart in int32_t. */
int neg_i32(int32_t x, int32_t *out) {
    if (x == INT32_MIN) {
        return -1;
    }
    *out = -x;
    return 0;
}

int main(void) {
    int32_t o = 0;
    assert(checked_add_i32(INT32_MAX, 1, &o) == -1);
    assert(checked_add_i32(10, 20, &o) == 0 && o == 30);
    assert(checked_mul_i32(100000, 100000, &o) == -1);
    assert(checked_mul_i32(6, 7, &o) == 0 && o == 42);
    assert(neg_i32(INT32_MIN, &o) == -1);
    assert(neg_i32(-5, &o) == 0 && o == 5);

    puts("09-01 OK");
    return 0;
}
