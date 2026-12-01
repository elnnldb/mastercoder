/*
 * Lab 16-02 — Roofline attained performance
 * WHY: Know if optimize arithmetic or bandwidth.
 * WORKED EXAMPLE: intensity=2, bw=100, peak=1000 → min(1000,200)=200.
 * HARD MODE: Wipe; plot ridge point bw/peak.
 */
#include <assert.h>
#include <stdio.h>

static double min_d(double a, double b) { return a < b ? a : b; }

static double attained(double peak_flops, double peak_bw, double intensity) {
    return min_d(peak_flops, peak_bw * intensity);
}

int main(void) {
    assert(attained(1000.0, 100.0, 2.0) == 200.0);
    assert(attained(1000.0, 100.0, 20.0) == 1000.0);
    puts("16-02 OK");
    return 0;
}
