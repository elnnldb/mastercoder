/*
 * Lab 19-02 — ring slot occupancy
 * WHY: Submitting when SQ full loses requests or blocks incorrectly.
 * WORKED EXAMPLE: depth=4; 4 inflight → full.
 * HARD MODE: Wipe; wrap head/tail indices.
 */
#include <assert.h>
#include <stdio.h>

static int sq_full(unsigned depth, unsigned inflight) {
    return inflight >= depth;
}

int main(void) {
    assert(!sq_full(4, 3));
    assert(sq_full(4, 4));
    puts("19-02 OK");
    return 0;
}
