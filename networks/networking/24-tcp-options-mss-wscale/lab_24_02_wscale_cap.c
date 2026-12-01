/*
 * Lab 24-02 — wscale cap
 *
 * WHY: Window scale shift capped at 14.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdio.h>
static int wscale_ok(unsigned shift) { return shift <= 14; }
int main(void) {
    assert(wscale_ok(7));
    assert(!wscale_ok(15));
    puts("24-02 OK");
    return 0;
}

