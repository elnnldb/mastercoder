/*
 * Lab 23-01 — pmtu update
 *
 * WHY: Update cache from advertised MTU.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdio.h>
static unsigned pmtu_update(unsigned cur, unsigned adv) {
    if (adv == 0 || adv >= cur) return cur;
    return adv;
}
int main(void) {
    assert(pmtu_update(1500, 1400) == 1400);
    assert(pmtu_update(1400, 1500) == 1400);
    assert(pmtu_update(1400, 0) == 1400);
    puts("23-01 OK");
    return 0;
}

