/*
 * Lab 23-02 — df oversized
 *
 * WHY: DF packet larger than PMTU must not be sent.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdio.h>
static int may_send(unsigned len, unsigned pmtu, int df) {
    if (!df) return len > 0;
    return len > 0 && len <= pmtu;
}
int main(void) {
    assert(may_send(1400, 1500, 1));
    assert(!may_send(1600, 1500, 1));
    puts("23-02 OK");
    return 0;
}

