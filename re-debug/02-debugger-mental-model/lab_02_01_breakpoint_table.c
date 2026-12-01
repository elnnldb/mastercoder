/*
 * Lab 02-01 — Breakpoints as data
 *
 * WHY: A debugger stores breakpoints as PC → enabled flags.
 *
 * WORKED EXAMPLE: Hit when PC matches an enabled BP.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdint.h>
#include <stdio.h>

typedef struct { uint64_t pc; int enabled; } bp_t;

int bp_hit(const bp_t *b, int n, uint64_t pc) {
    for (int i = 0; i < n; i++)
        if (b[i].enabled && b[i].pc == pc) return i;
    return -1;
}

int main(void) {
    bp_t b[] = {{0x1000, 1}, {0x2000, 0}, {0x3000, 1}};
    assert(bp_hit(b, 3, 0x1000) == 0);
    assert(bp_hit(b, 3, 0x2000) == -1);
    assert(bp_hit(b, 3, 0x3000) == 2);
    puts("02-01 OK");
    return 0;
}
