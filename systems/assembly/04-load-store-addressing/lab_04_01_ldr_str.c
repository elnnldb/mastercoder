/*
 * Lab 04-01 — ldr/str of 32-bit words
 */
#include <assert.h>
#include <stdint.h>
#include <stdio.h>

uint32_t asm_load_u32(const uint32_t *p);
void asm_store_u32(uint32_t *p, uint32_t v);

int main(void) {
    uint32_t x = 0xA1B2C3D4u;
    assert(asm_load_u32(&x) == 0xA1B2C3D4u);
    asm_store_u32(&x, 99);
    assert(x == 99);
    puts("04-01 OK");
    return 0;
}
