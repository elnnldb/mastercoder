/*
 * Lab 06-01 — AND / ORR / EOR
 */
#include <assert.h>
#include <stdint.h>
#include <stdio.h>

uint64_t asm_and64(uint64_t a, uint64_t b);
uint64_t asm_orr64(uint64_t a, uint64_t b);
uint64_t asm_eor64(uint64_t a, uint64_t b);

int main(void) {
    assert(asm_and64(0xF0, 0x3C) == 0x30);
    assert(asm_orr64(0xF0, 0x0F) == 0xFF);
    assert(asm_eor64(0xFF, 0x0F) == 0xF0);
    puts("06-01 OK");
    return 0;
}
