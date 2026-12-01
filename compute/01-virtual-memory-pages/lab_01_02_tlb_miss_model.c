/*
 * Lab 01-02 — TLB miss model
 *
 * WHY: Working set vs TLB capacity predicts miss rate sketch.
 *
 * WORKED EXAMPLE: pages_touched > tlb_entries ⇒ miss_rate rises.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdio.h>

double tlb_miss_rate(int pages_touched, int tlb_entries) {
    if (pages_touched <= 0) return 0.0;
    if (tlb_entries <= 0) return 1.0;
    if (pages_touched <= tlb_entries) return 0.0;
    return (double)(pages_touched - tlb_entries) / (double)pages_touched;
}

int main(void) {
    assert(tlb_miss_rate(32, 64) == 0.0);
    double r = tlb_miss_rate(100, 64);
    assert(r > 0.35 && r < 0.37);
    puts("01-02 OK");
    return 0;
}

