/*
 * Lab 07-01 — Leaf: no call, no LR spill required
 */
#include <assert.h>
#include <stdint.h>
#include <stdio.h>

uint64_t asm_leaf_muladd(uint64_t a, uint64_t b, uint64_t c);

int main(void) {
    assert(asm_leaf_muladd(3, 4, 5) == 17);
    assert(asm_leaf_muladd(0, 9, 1) == 1);
    puts("07-01 OK");
    return 0;
}
