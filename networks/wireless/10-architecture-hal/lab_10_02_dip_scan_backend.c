/*
 * Lab 10-02 — DIP scan backend
 *
 * WHY: Scan policy depends on injected backend — unit-test without silicon.
 *
 * WORKED EXAMPLE: count backends returning SSIDs.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdio.h>
#include <string.h>
#include "sim/sim.h"

typedef int (*scan_fn)(char out[][16], int max);

static int stub_scan(char out[][16], int max) {
    if (max < 2) return 0;
    strcpy(out[0], "a"); strcpy(out[1], "b");
    return 2;
}

int collect(scan_fn scan, char out[][16], int max) {
    if (!scan) return -1;
    return scan(out, max);
}

int main(void) {
    sim_reset_all();
    char ssids[4][16];
    assert(collect(stub_scan, ssids, 4) == 2);
    assert(strcmp(ssids[1], "b") == 0);
    puts("10-02 OK");
    return 0;
}
