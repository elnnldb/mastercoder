/*
 * Lab 03-01 — Frame pointer walk sketch
 *
 * WHY: Backtraces walk saved FP chain — toy linked frames.
 *
 * WORKED EXAMPLE: Collect return addresses.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdint.h>
#include <stdio.h>

typedef struct frame {
    struct frame *fp;
    uint64_t ret;
} frame_t;

int walk(const frame_t *fp, uint64_t *out, int max) {
    int n = 0;
    while (fp && n < max) {
        out[n++] = fp->ret;
        fp = fp->fp;
    }
    return n;
}

int main(void) {
    frame_t f2 = {NULL, 0x3000};
    frame_t f1 = {&f2, 0x2000};
    frame_t f0 = {&f1, 0x1000};
    uint64_t pcs[8];
    assert(walk(&f0, pcs, 8) == 3);
    assert(pcs[0] == 0x1000 && pcs[1] == 0x2000 && pcs[2] == 0x3000);
    puts("03-01 OK");
    return 0;
}
