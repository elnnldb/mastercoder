/*
 * Lab 00-01 — Minimize a failing input
 *
 * WHY: Debugging starts by shrinking the failing case.
 *
 * WORKED EXAMPLE: Binary-search a bad index in an array.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdio.h>

int is_bad_prefix(const int *a, int n) {
    for (int i = 0; i < n; i++)
        if (a[i] < 0)
            return 1;
    return 0;
}

/* Return index of first negative element via prefix bisect; -1 if none. */
int first_bad_index(const int *a, int n) {
    if (!is_bad_prefix(a, n))
        return -1;
    int lo = 0; /* length of known-good prefix */
    int hi = n; /* length of known-bad prefix */
    while (lo + 1 < hi) {
        int mid = (lo + hi) / 2;
        if (is_bad_prefix(a, mid))
            hi = mid;
        else
            lo = mid;
    }
    return lo; /* first bad sits at index lo */
}

int main(void) {
    int a[] = {1, 2, 3, -1, 5};
    assert(first_bad_index(a, 5) == 3);
    assert(a[first_bad_index(a, 5)] < 0);
    int b[] = {1, 2, 3};
    assert(first_bad_index(b, 3) == -1);
    puts("00-01 OK");
    return 0;
}
