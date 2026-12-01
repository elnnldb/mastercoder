/*
 * Lab 14-02 — Retry budget
 *
 * WHY: Bounded retries prevent retry storms on partial failure.
 *
 * WORKED EXAMPLE: Allow N attempts then fail.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdio.h>

typedef struct { int attempts; int max; } budget_t;

int try_once(budget_t *b, int succeed) {
    if (b->attempts >= b->max) return -1;
    b->attempts++;
    return succeed ? 0 : 1; /* 1 = retryable fail */
}

int main(void) {
    budget_t b = {0, 3};
    assert(try_once(&b, 0) == 1);
    assert(try_once(&b, 0) == 1);
    assert(try_once(&b, 1) == 0);
    budget_t c = {0, 2};
    assert(try_once(&c, 0) == 1);
    assert(try_once(&c, 0) == 1);
    assert(try_once(&c, 0) == -1);
    puts("14-02 OK");
    return 0;
}
