/*
 * Lab 22-02 — reassembly cap
 *
 * WHY: Reject oversize reassembled datagram.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdio.h>
static int accept_size(unsigned total, unsigned cap) {
    return total > 0 && total <= cap;
}
int main(void) {
    assert(accept_size(1500, 65535));
    assert(!accept_size(70000, 65535));
    puts("22-02 OK");
    return 0;
}

