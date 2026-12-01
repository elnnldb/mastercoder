/*
 * Lab 10-02 — Import stub heuristic
 *
 * WHY: Few imports + high entropy body is a packing smell (awareness).
 *
 * WORKED EXAMPLE: score risk from import_count + entropy flag.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdio.h>

int pack_risk(int import_count, int high_entropy) {
    int score = 0;
    if (import_count <= 2) score += 2;
    else if (import_count <= 5) score += 1;
    if (high_entropy) score += 2;
    return score;
}

int main(void) {
    assert(pack_risk(1, 1) >= 4);
    assert(pack_risk(20, 0) == 0);
    assert(pack_risk(4, 1) == 3);
    puts("10-02 OK");
    return 0;
}
