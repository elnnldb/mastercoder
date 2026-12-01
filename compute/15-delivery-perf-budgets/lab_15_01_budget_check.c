/*
 * Lab 15-01 — Perf budget check
 *
 * WHY: p99 budget is a release gate. Fail if measured exceeds budget.
 *
 * WORKED EXAMPLE: p99=120 vs budget 100 → fail.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdio.h>

int within_budget(double p99_ms, double budget_ms) {
    return p99_ms <= budget_ms;
}

int main(void) {
    assert(within_budget(90, 100));
    assert(!within_budget(120, 100));
    puts("15-01 OK");
    return 0;
}

