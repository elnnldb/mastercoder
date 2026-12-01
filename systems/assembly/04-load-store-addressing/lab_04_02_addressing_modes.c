/*
 * Lab 04-02 — Register-offset and immediate addressing
 */
#include <assert.h>
#include <stdint.h>
#include <stdio.h>

uint64_t asm_index_u64(const uint64_t *base, uint64_t index);
uint64_t asm_sum_two_u64(const uint64_t *p);

int main(void) {
    uint64_t a[4] = {10, 20, 30, 40};
    assert(asm_index_u64(a, 2) == 30);
    assert(asm_sum_two_u64(a) == 30);
    puts("04-02 OK");
    return 0;
}
