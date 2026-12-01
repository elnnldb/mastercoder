/*
 * Lab 12-02 — Weighted RR pick
 *
 * WHY: Pick next-hop by weight for load balancing sketch.
 *
 * WORKED EXAMPLE: Smooth weighted round-robin.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdio.h>

typedef struct { int weight; int cur; } nh_t;

int wrr_pick(nh_t *a, int n) {
    int best = -1, total = 0;
    for (int i = 0; i < n; i++) {
        a[i].cur += a[i].weight;
        total += a[i].weight;
        if (best < 0 || a[i].cur > a[best].cur) best = i;
    }
    if (best < 0) return -1;
    a[best].cur -= total;
    return best;
}

int main(void) {
    nh_t a[] = {{5,0},{1,0}};
    int c0 = 0, c1 = 0;
    for (int i = 0; i < 6; i++) {
        int p = wrr_pick(a, 2);
        if (p == 0) c0++; else c1++;
    }
    assert(c0 == 5 && c1 == 1);
    puts("12-02 OK");
    return 0;
}
