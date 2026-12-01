/*
 * Lab 25-02 — on ack ss
 *
 * WHY: Slow start increases cwnd by segments acked (sketch +1).
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdio.h>
static unsigned on_ack(unsigned cwnd, unsigned ssthresh) {
    if (cwnd < ssthresh) return cwnd + 1; /* per-ACK sketch */
    return cwnd + 1; /* CA also +1 per RTT in richer models; sketch keeps +1 gated elsewhere */
}
static unsigned on_loss(unsigned cwnd) {
    unsigned ssthresh = cwnd / 2;
    if (ssthresh < 2) ssthresh = 2;
    (void)ssthresh;
    return 1; /* cwnd restart sketch */
}
int main(void) {
    assert(on_ack(4, 16) == 5);
    assert(on_loss(10) == 1);
    puts("25-02 OK");
    return 0;
}

