/*
 * Lab 12-01 — Bisect harness sim
 *
 * WHY: Binary search commits for first bad — XP for regressions.
 *
 * WORKED EXAMPLE: Find first failing revision.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdio.h>

int is_bad(int rev, int first_bad) { return rev >= first_bad; }

int bisect(int good, int bad, int first_bad) {
    while (good + 1 < bad) {
        int mid = good + (bad - good) / 2;
        if (is_bad(mid, first_bad)) bad = mid;
        else good = mid;
    }
    return bad;
}

int main(void) {
    assert(bisect(0, 100, 73) == 73);
    assert(bisect(10, 11, 11) == 11);
    puts("12-01 OK");
    return 0;
}
