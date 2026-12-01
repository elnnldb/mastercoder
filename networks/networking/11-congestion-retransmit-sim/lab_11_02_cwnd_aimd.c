/*
 * Lab 11-02 — AIMD congestion window
 *
 * WHY: Additive increase / multiplicative decrease on loss.
 *
 * WORKED EXAMPLE: Grow on ack, halve on loss.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdio.h>

typedef struct { int cwnd; int ssthresh; } cc_t;

void on_ack(cc_t *c) {
    if (c->cwnd < c->ssthresh) c->cwnd *= 2; /* slow start sketch */
    else c->cwnd += 1;
}

void on_loss(cc_t *c) {
    c->ssthresh = c->cwnd / 2;
    if (c->ssthresh < 1) c->ssthresh = 1;
    c->cwnd = c->ssthresh;
}

int main(void) {
    cc_t c = {1, 8};
    on_ack(&c); assert(c.cwnd == 2);
    on_ack(&c); assert(c.cwnd == 4);
    on_ack(&c); assert(c.cwnd == 8);
    on_ack(&c); assert(c.cwnd == 9); /* AI */
    on_loss(&c); assert(c.cwnd == 4 && c.ssthresh == 4);
    puts("11-02 OK");
    return 0;
}
