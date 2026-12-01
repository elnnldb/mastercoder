/*
 * Lab 05-01 — Batch amortize
 *
 * WHY: Fixed syscall cost amortizes over batch size.
 *
 * WORKED EXAMPLE: cost_per = fixed/batch + per_item.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdio.h>

double cost_per_item(double fixed, double per, int batch) {
    if (batch <= 0) return 1e300;
    return fixed / (double)batch + per;
}

int main(void) {
    double c1 = cost_per_item(100, 1, 1);
    double c10 = cost_per_item(100, 1, 10);
    assert(c1 > c10);
    assert(c10 == 11.0);
    puts("05-01 OK");
    return 0;
}

