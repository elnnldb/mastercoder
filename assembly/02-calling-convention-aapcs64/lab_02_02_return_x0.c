/*
 * Lab 02-02 — Integer return lives in x0
 */
#include <assert.h>
#include <stdint.h>
#include <stdio.h>

uint64_t asm_pair_sum(uint64_t x, uint64_t y);
int64_t asm_neg_i64(int64_t v);

int main(void) {
    assert(asm_pair_sum(10, 32) == 42);
    assert(asm_neg_i64(5) == -5);
    assert(asm_neg_i64(-3) == 3);
    puts("02-02 OK");
    return 0;
}
