/*
 * Lab 04-02 — Route table insert
 *
 * WHY: Keep routes sorted by prefix length descending for LPM scans.
 *
 * WORKED EXAMPLE: Insert and preserve order.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdio.h>
#include <string.h>

typedef struct { unsigned plen; int nh; } route_t;

int insert_route(route_t *t, int *n, int cap, unsigned plen, int nh) {
    if (*n >= cap) return -1;
    int i = *n;
    while (i > 0 && t[i - 1].plen < plen) {
        t[i] = t[i - 1];
        i--;
    }
    t[i].plen = plen;
    t[i].nh = nh;
    (*n)++;
    return 0;
}

int main(void) {
    route_t t[8];
    int n = 0;
    assert(insert_route(t, &n, 8, 8, 1) == 0);
    assert(insert_route(t, &n, 8, 24, 3) == 0);
    assert(insert_route(t, &n, 8, 16, 2) == 0);
    assert(n == 3);
    assert(t[0].plen == 24 && t[1].plen == 16 && t[2].plen == 8);
    puts("04-02 OK");
    return 0;
}
