/*
 * Lab 17-01 — query depth cap
 * WHY: Nested selection sets DoS resolvers.
 * WORKED EXAMPLE: depth 3 ok; depth 8 over cap 5 → reject.
 * HARD MODE: Wipe; add fragment spread depth.
 */
#include <assert.h>
#include <stdio.h>

static int depth_ok(int depth, int cap) {
    return depth >= 1 && depth <= cap;
}

int main(void) {
    assert(depth_ok(3, 5));
    assert(!depth_ok(8, 5));
    assert(!depth_ok(0, 5));
    puts("17-01 OK");
    return 0;
}
