/*
 * Lab 03-02 — Spill locals to stack slots
 */
#include <assert.h>
#include <stdint.h>
#include <stdio.h>

uint64_t asm_spill_add(uint64_t a, uint64_t b);

int main(void) {
    assert(asm_spill_add(11, 31) == 42);
    assert(asm_spill_add(0, 0) == 0);
    puts("03-02 OK");
    return 0;
}
