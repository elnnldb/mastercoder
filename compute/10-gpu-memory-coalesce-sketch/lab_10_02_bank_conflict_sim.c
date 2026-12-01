/*
 * Lab 10-02 — Shared-memory bank conflict sim (host)
 *
 * WHY: Same bank + different addresses ⇒ serialized shared loads.
 *
 * WORKED EXAMPLE: 32 banks; conflict degree = max lanes per bank.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdio.h>

#define BANKS 32

static int bank_of(int index) { return index % BANKS; }

static int conflict_degree(const int *indices, int n) {
    int counts[BANKS];
    for (int i = 0; i < BANKS; i++) counts[i] = 0;
    if (n <= 0) return 0;
    for (int i = 0; i < n; i++) counts[bank_of(indices[i])]++;
    int max = 0;
    for (int i = 0; i < BANKS; i++)
        if (counts[i] > max) max = counts[i];
    return max;
}

int main(void) {
    int idx[32];
    for (int i = 0; i < 32; i++) idx[i] = i;
    assert(conflict_degree(idx, 32) == 1);

    assert(bank_of(0) == bank_of(32));
    int same_bank[] = {0, 32, 64};
    assert(conflict_degree(same_bank, 3) == 3);

    puts("10-02 OK");
    return 0;
}
