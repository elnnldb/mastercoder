/*
 * Lab 11-02 — Pinned vs pageable sketch (host)
 *
 * WHY: Pageable needs an extra staging copy; pinned can DMA directly.
 *
 * WORKED EXAMPLE: effective_bw_pageable < pinned by staging factor.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stddef.h>
#include <stdio.h>
#include <string.h>

static double effective_bandwidth(double peak_bps, int pinned, double staging_factor) {
    if (peak_bps <= 0.0) return -1.0;
    return pinned ? peak_bps : peak_bps * staging_factor;
}

static const char *faster_choice(size_t nbytes, double peak) {
    double t_pin = (double)nbytes / effective_bandwidth(peak, 1, 0.5);
    double t_page = (double)nbytes / effective_bandwidth(peak, 0, 0.5);
    return t_pin <= t_page ? "pinned" : "pageable";
}

int main(void) {
    assert(effective_bandwidth(12e9, 1, 0.5) > effective_bandwidth(12e9, 0, 0.5));
    assert(strcmp(faster_choice(1u << 20, 12e9), "pinned") == 0);
    assert(effective_bandwidth(0.0, 1, 0.5) < 0.0);

    puts("11-02 OK");
    return 0;
}
