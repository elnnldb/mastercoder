/*
 * Lab 09-01 — Clang/GCC extended asm add
 */
#include <assert.h>
#include <stdint.h>
#include <stdio.h>

uint64_t inline_add(uint64_t a, uint64_t b) {
    uint64_t out;
    __asm__ volatile("add %0, %1, %2" : "=r"(out) : "r"(a), "r"(b));
    return out;
}

int main(void) {
    assert(inline_add(20, 22) == 42);
    assert(inline_add(0, 0) == 0);
    puts("09-01 OK");
    return 0;
}
