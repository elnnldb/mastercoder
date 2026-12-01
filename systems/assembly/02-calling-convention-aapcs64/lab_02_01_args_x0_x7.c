/*
 * Lab 02-01 — First eight integer args in x0–x7
 */
#include <assert.h>
#include <stdint.h>
#include <stdio.h>

uint64_t asm_sum8(uint64_t a, uint64_t b, uint64_t c, uint64_t d,
                  uint64_t e, uint64_t f, uint64_t g, uint64_t h);

int main(void) {
    assert(asm_sum8(1,2,3,4,5,6,7,8) == 36);
    assert(asm_sum8(0,0,0,0,0,0,0,0) == 0);
    puts("02-01 OK");
    return 0;
}
