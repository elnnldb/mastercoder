/*
 * Lab 01-01 — mov + add (.S)
 * WHY: First linked assembly symbols from C.
 */
#include <assert.h>
#include <stdint.h>
#include <stdio.h>

uint64_t asm_add_u64(uint64_t a, uint64_t b);
uint64_t asm_mov_const42(void);

int main(void) {
    assert(asm_add_u64(2, 3) == 5);
    assert(asm_add_u64(100, 1) == 101);
    assert(asm_mov_const42() == 42);
    puts("01-01 OK");
    return 0;
}
