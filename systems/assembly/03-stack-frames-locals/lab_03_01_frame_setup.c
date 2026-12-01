/*
 * Lab 03-01 — stp/ldp frame for FP/LR
 */
#include <assert.h>
#include <stdint.h>
#include <stdio.h>

uint64_t asm_frame_identity(uint64_t v);

int main(void) {
    assert(asm_frame_identity(0) == 0);
    assert(asm_frame_identity(123456789ULL) == 123456789ULL);
    puts("03-01 OK");
    return 0;
}
