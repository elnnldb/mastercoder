/*
 * Lab 09-02 — Constraints + memory clobber sketch
 */
#include <assert.h>
#include <stdint.h>
#include <stdio.h>

void inline_store_add(uint64_t *dst, uint64_t a, uint64_t b) {
    uint64_t tmp;
    __asm__ volatile(
        "add %0, %1, %2\n\t"
        "str %0, [%3]"
        : "=&r"(tmp)
        : "r"(a), "r"(b), "r"(dst)
        : "memory");
}

uint64_t inline_lsl(uint64_t v, uint64_t s) {
    uint64_t out;
    __asm__ volatile("lsl %0, %1, %2" : "=r"(out) : "r"(v), "r"(s));
    return out;
}

int main(void) {
    uint64_t x = 0;
    inline_store_add(&x, 40, 2);
    assert(x == 42);
    assert(inline_lsl(3, 2) == 12);
    puts("09-02 OK");
    return 0;
}
