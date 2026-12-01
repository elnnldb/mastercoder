/*
 * Lab 16-01 — Packet metric counters
 *
 * WHY: Delivery needs counters: rx/tx/drop — increment safely.
 *
 * WORKED EXAMPLE: Track drops by reason.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdio.h>

typedef struct {
    unsigned long rx, tx, drop_acl, drop_oom;
} metrics_t;

void on_rx(metrics_t *m) { m->rx++; }
void on_tx(metrics_t *m) { m->tx++; }
void on_drop_acl(metrics_t *m) { m->drop_acl++; }
void on_drop_oom(metrics_t *m) { m->drop_oom++; }

int main(void) {
    metrics_t m = {0};
    on_rx(&m); on_rx(&m); on_tx(&m); on_drop_acl(&m);
    assert(m.rx == 2 && m.tx == 1 && m.drop_acl == 1 && m.drop_oom == 0);
    puts("16-01 OK");
    return 0;
}
