/*
 * Lab 12-02 — Stack canary check sketch
 *
 * WHY: Canaries detect smashes at return — model the check.
 *
 * WORKED EXAMPLE: fail when canary mutated.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdint.h>
#include <stdio.h>

typedef struct {
    uint8_t locals[8];
    uint32_t canary;
} frame_t;

int epilogue_ok(const frame_t *f, uint32_t expected) {
    return f->canary == expected;
}

int main(void) {
    frame_t f;
    for (int i = 0; i < 8; i++) f.locals[i] = 0;
    f.canary = 0xDEADBEEFu;
    assert(epilogue_ok(&f, 0xDEADBEEFu));
    f.canary = 0;
    assert(!epilogue_ok(&f, 0xDEADBEEFu));
    puts("12-02 OK");
    return 0;
}
