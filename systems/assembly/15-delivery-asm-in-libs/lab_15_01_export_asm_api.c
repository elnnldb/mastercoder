/*
 * Lab 15-01 — Exported asm helper used like a tiny library API
 */
#include <assert.h>
#include <stdint.h>
#include <stdio.h>

uint32_t asm_lib_checksum32(const void *p, uint64_t n);

int main(void) {
    const char *s = "AB";
    assert(asm_lib_checksum32(s, 2) == (uint32_t)('A' + 'B'));
    assert(asm_lib_checksum32(s, 0) == 0);
    puts("15-01 OK");
    return 0;
}
