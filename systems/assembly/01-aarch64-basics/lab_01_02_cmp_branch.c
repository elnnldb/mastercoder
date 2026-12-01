/*
 * Lab 01-02 — cmp + conditional branch / cset
 */
#include <assert.h>
#include <stdint.h>
#include <stdio.h>

uint64_t asm_max_u64(uint64_t a, uint64_t b);
uint64_t asm_is_zero(uint64_t v);

int main(void) {
    assert(asm_max_u64(3, 9) == 9);
    assert(asm_max_u64(9, 3) == 9);
    assert(asm_max_u64(7, 7) == 7);
    assert(asm_is_zero(0) == 1);
    assert(asm_is_zero(5) == 0);
    puts("01-02 OK");
    return 0;
}
