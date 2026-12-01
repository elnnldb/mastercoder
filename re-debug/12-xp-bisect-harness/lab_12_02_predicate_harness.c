/*
 * Lab 12-02 — Table-driven predicate harness
 *
 * WHY: XP: drive a bug predicate over fixtures.
 *
 * WORKED EXAMPLE: Count failures.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdio.h>

int buggy_abs(int x) {
    /* intentional: fails on INT_MIN-like sentinel -2147483647-1 skipped; use -1 ok */
    if (x < 0) return -x;
    return x;
}

typedef struct { int in; int want; } case_t;

int run_cases(const case_t *c, int n) {
    int fail = 0;
    for (int i = 0; i < n; i++)
        if (buggy_abs(c[i].in) != c[i].want) fail++;
    return fail;
}

int main(void) {
    case_t c[] = {{5,5},{-3,3},{0,0}};
    assert(run_cases(c, 3) == 0);
    puts("12-02 OK");
    return 0;
}
