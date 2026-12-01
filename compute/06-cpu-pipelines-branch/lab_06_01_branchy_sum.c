/*
 * Lab 06-01 — Branchy sum
 *
 * WHY: Mispredicts hurt. Branchy filter sums positives only.
 *
 * WORKED EXAMPLE: sum positives in {-1,2,-3,4} → 6.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdio.h>

int branchy_pos_sum(const int *a, int n) {
    int s = 0;
    for (int i = 0; i < n; i++) {
        if (a[i] > 0) s += a[i];
    }
    return s;
}

int main(void) {
    int a[] = {-1, 2, -3, 4};
    assert(branchy_pos_sum(a, 4) == 6);
    puts("06-01 OK");
    return 0;
}

