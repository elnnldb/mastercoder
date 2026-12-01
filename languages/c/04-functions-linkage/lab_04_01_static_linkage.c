/*
 * Lab 04-01 — static helpers & encapsulation
 *
 * WHY: Internal linkage keeps implementation details out of the ABI — headers stay small and stable.
 *
 * WORKED EXAMPLE: counter_next uses static state; clamp is file-local.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdio.h>

/* File-scope static: this symbol is not exported to the linker. */
static int clamp(int v, int lo, int hi) {
    if (v < lo) {
        return lo;
    }
    if (v > hi) {
        return hi;
    }
    return v;
}

/* Module-private counter — demonstrates static storage duration. */
static int g_counter;

void counter_reset(void) {
    g_counter = 0;
}

int counter_next(void) {
    /* Overflow of signed int is UB — keep in a sane range for the lab. */
    g_counter = clamp(g_counter + 1, 0, 1000000);
    return g_counter;
}

int public_scale(int v) {
    /* Public API can call static helpers freely within the TU. */
    return clamp(v * 2, -100, 100);
}

int main(void) {
    counter_reset();
    assert(counter_next() == 1);
    assert(counter_next() == 2);
    counter_reset();
    assert(counter_next() == 1);

    assert(public_scale(30) == 60);
    assert(public_scale(80) == 100);
    assert(public_scale(-80) == -100);

    puts("04-01 OK");
    return 0;
}
