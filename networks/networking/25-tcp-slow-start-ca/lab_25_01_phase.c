/*
 * Lab 25-01 — phase
 *
 * WHY: Classify SS vs CA by cwnd vs ssthresh.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdio.h>
typedef enum { SS, CA } phase_t;
static phase_t phase(unsigned cwnd, unsigned ssthresh) {
    return cwnd < ssthresh ? SS : CA;
}
int main(void) {
    assert(phase(2, 16) == SS);
    assert(phase(16, 16) == CA);
    puts("25-01 OK");
    return 0;
}

