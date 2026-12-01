/*
 * Lab 13-02 — Stats summary
 *
 * WHY: Report min/median/mean; prefer median for noisy benches.
 *
 * WORKED EXAMPLE: samples {3,1,2} → min1 median2 mean2.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdio.h>
#include <stdlib.h>

static int cmp_dbl(const void *a, const void *b) {
    double x = *(const double *)a, y = *(const double *)b;
    return (x > y) - (x < y);
}

typedef struct { double min, median, mean; } Stats;

Stats summarize(double *xs, int n) {
    Stats s = {0};
    if (n <= 0) return s;
    double sum = 0;
    for (int i = 0; i < n; i++) sum += xs[i];
    qsort(xs, (size_t)n, sizeof(double), cmp_dbl);
    s.min = xs[0];
    s.mean = sum / n;
    s.median = xs[n / 2];
    return s;
}

int main(void) {
    double xs[] = {3, 1, 2};
    Stats s = summarize(xs, 3);
    assert(s.min == 1 && s.median == 2 && s.mean == 2);
    puts("13-02 OK");
    return 0;
}

