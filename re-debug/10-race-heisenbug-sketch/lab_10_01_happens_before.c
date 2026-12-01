/*
 * Lab 10-01 — Happens-before edges
 *
 * WHY: Race detection needs ordering edges — model HB as pairs.
 *
 * WORKED EXAMPLE: Detect concurrent writes without HB.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdio.h>

typedef struct { int a, b; } edge_t; /* a happens-before b */

int hb(const edge_t *e, int n, int x, int y) {
    /* direct only for sketch */
    for (int i = 0; i < n; i++) if (e[i].a == x && e[i].b == y) return 1;
    return 0;
}

int race_writes(int w1, int w2, const edge_t *e, int n) {
    return !hb(e, n, w1, w2) && !hb(e, n, w2, w1);
}

int main(void) {
    edge_t e[] = {{1, 2}, {2, 3}};
    assert(!race_writes(1, 2, e, 2));
    assert(race_writes(1, 4, e, 2));
    puts("10-01 OK");
    return 0;
}
