/*
 * Lab 11-01 — PCIe transfer budget (host)
 *
 * WHY: H2D/D2H often dominate. Time = bytes / bandwidth + latency.
 *
 * WORKED EXAMPLE: 256MiB @ 12 GB/s + 10µs latency.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stddef.h>
#include <stdio.h>

static double transfer_seconds(size_t nbytes, double bandwidth_bps, double latency_s) {
    if (bandwidth_bps <= 0.0) return -1.0;
    return latency_s + (double)nbytes / bandwidth_bps;
}

/* Total when fully overlapped = max; else sum if serialized. */
static double overlaps_compute(double transfer_s, double compute_s) {
    return transfer_s > compute_s ? transfer_s : compute_s;
}

int main(void) {
    size_t n = 256u * 1024u * 1024u;
    double t = transfer_seconds(n, 12e9, 10e-6);
    assert(t > 0.02 && t < 0.03);
    assert(overlaps_compute(0.02, 0.05) == 0.05);
    assert(transfer_seconds(1, 0.0, 0.0) < 0.0);

    puts("11-01 OK");
    return 0;
}
