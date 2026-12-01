/*
 * Lab 05-02 — Stack frame layout sketch
 *
 * WHY: Compute offsets for locals and saved regs in a toy frame.
 *
 * WORKED EXAMPLE: FP-relative offsets.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdio.h>

typedef struct {
    int saved_regs; /* count */
    int local_bytes;
} frame_t;

int local_offset(const frame_t *f, int local_index, int local_size) {
    /* locals grow down from FP-saved_area */
    int base = -(f->saved_regs * 8 + (local_index + 1) * local_size);
    (void)f;
    return base;
}

int main(void) {
    frame_t f = {2, 16};
    assert(local_offset(&f, 0, 8) == -(2 * 8 + 8));
    assert(local_offset(&f, 1, 8) == -(2 * 8 + 16));
    puts("05-02 OK");
    return 0;
}
