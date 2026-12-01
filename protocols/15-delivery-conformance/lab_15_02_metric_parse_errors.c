/*
 * Lab 15-02 — Parse error metrics
 *
 * WHY: Count OK / want_more / err for SLOs and regression gates.
 *
 * WORKED EXAMPLE: 10 parses → 7 ok, 2 want_more, 1 err.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdio.h>

typedef struct {
    unsigned ok, want_more, err;
} metrics_t;

static void note(metrics_t *m, int status) {
    if (status == 0) m->ok++;
    else if (status == 1) m->want_more++;
    else m->err++;
}

static double err_rate(metrics_t m) {
    unsigned t = m.ok + m.want_more + m.err;
    if (!t) return 0.0;
    return (double)m.err / (double)t;
}

int main(void) {
    metrics_t m = {0};
    for (int i = 0; i < 7; i++) note(&m, 0);
    note(&m, 1); note(&m, 1); note(&m, -1);
    assert(m.ok == 7 && m.want_more == 2 && m.err == 1);
    assert(err_rate(m) > 0.09 && err_rate(m) < 0.11);
    puts("15-02 OK");
    return 0;
}
