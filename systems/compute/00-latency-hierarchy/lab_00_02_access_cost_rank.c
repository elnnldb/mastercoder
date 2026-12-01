/*
 * Lab 00-02 — Access cost rank
 *
 * WHY: Sort access patterns by estimated cost to choose algorithms.
 *
 * WORKED EXAMPLE: sequential RAM beats random SSD in our cost model.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdio.h>
#include <string.h>

typedef struct {
    const char *name;
    int cost;
} Access;

static int cmp_cost(const void *a, const void *b) {
    const Access *x = a, *y = b;
    return x->cost - y->cost;
}

#include <stdlib.h>

int main(void) {
    Access xs[] = {
        {"seq_ram", 10},
        {"rand_ram", 40},
        {"seq_ssd", 1000},
        {"rand_ssd", 8000},
    };
    size_t n = sizeof xs / sizeof xs[0];
    qsort(xs, n, sizeof xs[0], cmp_cost);
    assert(strcmp(xs[0].name, "seq_ram") == 0);
    assert(strcmp(xs[n - 1].name, "rand_ssd") == 0);
    puts("00-02 OK");
    return 0;
}

