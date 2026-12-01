/*
 * Lab 01-01 — Assert preconditions
 *
 * WHY: Assertions document contracts — fail fast on violations.
 *
 * WORKED EXAMPLE: Check pointer/range preconditions.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdio.h>

int safe_index(const int *a, int n, int i) {
    assert(a != NULL);
    assert(n >= 0);
    assert(i >= 0 && i < n);
    return a[i];
}

int main(void) {
    int a[] = {10, 20, 30};
    assert(safe_index(a, 3, 1) == 20);
    puts("01-01 OK");
    return 0;
}
