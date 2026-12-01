/*
 * Lab 12-02 — Roofline point
 *
 * WHY: Operational intensity = flops/bytes; attainable = min(peak_flops, peak_bw*I).
 *
 * WORKED EXAMPLE: Low intensity → memory bound.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdio.h>

double intensity(double flops, double bytes) {
    if (bytes <= 0) return 0;
    return flops / bytes;
}

double attainable(double I, double peak_flops, double peak_bw) {
    double mem = peak_bw * I;
    return mem < peak_flops ? mem : peak_flops;
}

int main(void) {
    double I = intensity(8, 64); /* 0.125 */
    assert(I == 0.125);
    double a = attainable(I, 100.0, 50.0); /* 6.25 */
    assert(a > 6.0 && a < 7.0);
    puts("12-02 OK");
    return 0;
}

