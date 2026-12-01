/*
 * Lab 08-02 — Latency vs batching
 *
 * WHY: Batching cuts radio wakes but raises latency — measure both.
 *
 * WORKED EXAMPLE: choose batch size under latency cap.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdio.h>
#include "sim/sim.h"

unsigned batch_latency_ms(unsigned batch, unsigned interval_ms) {
    return batch * interval_ms;
}

int choose_batch(unsigned interval_ms, unsigned max_latency_ms, unsigned max_batch) {
    for (unsigned b = max_batch; b >= 1; b--) {
        if (batch_latency_ms(b, interval_ms) <= max_latency_ms) return (int)b;
    }
    return 1;
}

int main(void) {
    sim_reset_all();
    assert(batch_latency_ms(4, 50) == 200);
    assert(choose_batch(50, 200, 8) == 4);
    assert(choose_batch(50, 40, 8) == 1);
    puts("08-02 OK");
    return 0;
}
