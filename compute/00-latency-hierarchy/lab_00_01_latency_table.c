/*
 * Lab 00-01 — Latency hierarchy table
 *
 * WHY: Numbers beat vibes. Encode relative costs of L1/L2/RAM/SSD/net.
 *
 * WORKED EXAMPLE: rank_latency(L1) < rank_latency(RAM) < rank_latency(NET).
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdio.h>

typedef enum { L1 = 0, L2 = 1, L3 = 2, RAM = 3, SSD = 4, NET = 5 } MemTier;

/* Approximate nanoseconds (teaching constants). */
static const int NS[] = {1, 4, 12, 100, 100000, 500000};

int latency_ns(MemTier t) { return NS[t]; }

int rank_faster(MemTier a, MemTier b) {
    return latency_ns(a) < latency_ns(b);
}

int main(void) {
    assert(rank_faster(L1, L2));
    assert(rank_faster(L2, RAM));
    assert(rank_faster(RAM, SSD));
    assert(rank_faster(SSD, NET));
    assert(latency_ns(L1) == 1);
    puts("00-01 OK");
    return 0;
}

