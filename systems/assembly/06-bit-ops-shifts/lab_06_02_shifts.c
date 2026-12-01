/*
 * Lab 06-02 — LSL / LSR / ASR
 */
#include <assert.h>
#include <stdint.h>
#include <stdio.h>

uint64_t asm_lsl(uint64_t v, uint64_t s);
uint64_t asm_lsr(uint64_t v, uint64_t s);
int64_t asm_asr(int64_t v, uint64_t s);

int main(void) {
    assert(asm_lsl(3, 2) == 12);
    assert(asm_lsr(0x80, 4) == 0x08);
    assert(asm_asr(-8, 1) == -4);
    puts("06-02 OK");
    return 0;
}
