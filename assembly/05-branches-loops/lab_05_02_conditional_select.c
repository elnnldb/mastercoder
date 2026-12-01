/*
 * Lab 05-02 — cneg / csel without branches
 */
#include <assert.h>
#include <stdint.h>
#include <stdio.h>

int64_t asm_abs_i64(int64_t v);
uint64_t asm_clamp_u64(uint64_t v, uint64_t lo, uint64_t hi);

int main(void) {
    assert(asm_abs_i64(-7) == 7);
    assert(asm_abs_i64(7) == 7);
    assert(asm_clamp_u64(5, 10, 20) == 10);
    assert(asm_clamp_u64(15, 10, 20) == 15);
    assert(asm_clamp_u64(25, 10, 20) == 20);
    puts("05-02 OK");
    return 0;
}
