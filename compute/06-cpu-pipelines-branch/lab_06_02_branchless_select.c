/*
 * Lab 06-02 — Branchless select
 *
 * WHY: Branchless select uses masks to avoid unpredictable branches.
 *
 * WORKED EXAMPLE: select(cond,x,y) and branchless abs.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdio.h>
#include <stdint.h>

int branchless_select(int cond, int x, int y) {
    /* cond treated as 0/1 */
    return y ^ ((x ^ y) & -!!cond);
}

int branchless_abs(int x) {
    int m = x >> 31; /* arithmetic */
    return (x + m) ^ m;
}

int main(void) {
    assert(branchless_select(1, 10, 20) == 10);
    assert(branchless_select(0, 10, 20) == 20);
    assert(branchless_abs(-5) == 5);
    assert(branchless_abs(5) == 5);
    puts("06-02 OK");
    return 0;
}

