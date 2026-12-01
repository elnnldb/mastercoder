/*
 * Lab 05-01 — Counted loop summing 1..n
 */
#include <assert.h>
#include <stdint.h>
#include <stdio.h>

uint64_t asm_sum_n(uint64_t n);

int main(void) {
    assert(asm_sum_n(0) == 0);
    assert(asm_sum_n(1) == 1);
    assert(asm_sum_n(5) == 15);
    assert(asm_sum_n(10) == 55);
    puts("05-01 OK");
    return 0;
}
