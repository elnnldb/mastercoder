/*
 * Lab 15-02 — Regression gate
 *
 * WHY: Compare against baseline; allow small noise epsilon.
 *
 * WORKED EXAMPLE: new=110, base=100, eps=5% → regression.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdio.h>

int is_regression(double baseline, double measured, double eps_ratio) {
    if (baseline <= 0) return 1;
    return measured > baseline * (1.0 + eps_ratio);
}

int main(void) {
    assert(!is_regression(100, 104, 0.05));
    assert(is_regression(100, 110, 0.05));
    puts("15-02 OK");
    return 0;
}

