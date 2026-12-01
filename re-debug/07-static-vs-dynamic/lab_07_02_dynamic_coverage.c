/*
 * Lab 07-02 — Dynamic block coverage
 *
 * WHY: Dynamic: mark blocks hit at runtime.
 *
 * WORKED EXAMPLE: Coverage bitmap from execution log.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdio.h>
#include <string.h>

void mark(unsigned char *cov, int n, int blk) {
    if (blk >= 0 && blk < n) cov[blk] = 1;
}

int covered(const unsigned char *cov, int n) {
    int c = 0;
    for (int i = 0; i < n; i++) if (cov[i]) c++;
    return c;
}

int main(void) {
    unsigned char cov[8];
    memset(cov, 0, sizeof cov);
    int log[] = {0, 1, 1, 4};
    for (int i = 0; i < 4; i++) mark(cov, 8, log[i]);
    assert(covered(cov, 8) == 3);
    assert(cov[4] == 1 && cov[2] == 0);
    puts("07-02 OK");
    return 0;
}
