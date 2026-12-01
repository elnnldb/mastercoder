/*
 * Lab 16-01 — NUMA access cost
 * WHY: Remote hops dominate latency-sensitive services.
 * WORKED EXAMPLE: local=100ns remote=factor*local.
 * HARD MODE: Wipe; model 4-node distance matrix.
 */
#include <assert.h>
#include <stdio.h>

static double access_ns(int same_node, double local_ns, double remote_factor) {
    return same_node ? local_ns : local_ns * remote_factor;
}

int main(void) {
    assert(access_ns(1, 100.0, 2.0) == 100.0);
    assert(access_ns(0, 100.0, 2.0) == 200.0);
    puts("16-01 OK");
    return 0;
}
