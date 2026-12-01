/*
 * Lab 11-01 — Retransmit on timeout
 *
 * WHY: Simulate RTO: if ack not seen by deadline, retransmit once.
 *
 * WORKED EXAMPLE: Track send time vs ack time.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdio.h>

typedef struct {
    int sent;
    int send_t;
    int acked;
    int retrans;
} seg_t;

void on_timeout(seg_t *s, int now, int rto) {
    if (s->sent && !s->acked && now - s->send_t >= rto) {
        s->retrans++;
        s->send_t = now;
    }
}

void on_ack(seg_t *s) { s->acked = 1; }

int main(void) {
    seg_t s = {1, 0, 0, 0};
    on_timeout(&s, 50, 100);
    assert(s.retrans == 0);
    on_timeout(&s, 100, 100);
    assert(s.retrans == 1 && s.send_t == 100);
    on_ack(&s);
    on_timeout(&s, 250, 100);
    assert(s.retrans == 1);
    puts("11-01 OK");
    return 0;
}
