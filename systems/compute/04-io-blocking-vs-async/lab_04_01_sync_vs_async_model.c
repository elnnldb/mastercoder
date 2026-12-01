/*
 * Lab 04-01 — Sync vs async model
 *
 * WHY: Blocking holds the thread for full latency; async overlaps waits.
 *
 * WORKED EXAMPLE: async total ≈ max latencies when overlapped; sync sums them.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdio.h>

int sync_total_ms(const int *lat, int n) {
    int s = 0;
    for (int i = 0; i < n; i++) s += lat[i];
    return s;
}

int async_overlap_ms(const int *lat, int n) {
    int m = 0;
    for (int i = 0; i < n; i++) if (lat[i] > m) m = lat[i];
    return m;
}

int main(void) {
    int lat[] = {10, 20, 15};
    assert(sync_total_ms(lat, 3) == 45);
    assert(async_overlap_ms(lat, 3) == 20);
    puts("04-01 OK");
    return 0;
}

