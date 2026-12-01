/*
 * Lab 07-02 — Nonleaf must preserve LR across bl
 */
#include <assert.h>
#include <stdint.h>
#include <stdio.h>

uint64_t asm_double_via_add(uint64_t v);

int main(void) {
    assert(asm_double_via_add(21) == 42);
    assert(asm_double_via_add(0) == 0);
    puts("07-02 OK");
    return 0;
}
