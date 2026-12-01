/*
 * Lab 06-01 — PE DOS + NT headers (light)
 *
 * WHY: PE starts with MZ and e_lfanew → PE\0\0.
 *
 * WORKED EXAMPLE: validate DOS + PE signature.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>

int parse_pe_sig(const uint8_t *p, size_t n, uint32_t *pe_off) {
    if (n < 0x40) return -1;
    if (p[0] != 'M' || p[1] != 'Z') return -1;
    uint32_t off = (uint32_t)(p[0x3C] | (p[0x3D]<<8) | (p[0x3E]<<16) | (p[0x3F]<<24));
    if (off + 4 > n) return -1;
    if (p[off] != 'P' || p[off+1] != 'E' || p[off+2] != 0 || p[off+3] != 0) return -1;
    *pe_off = off;
    return 0;
}

int main(void) {
    uint8_t buf[128]; memset(buf, 0, sizeof buf);
    buf[0] = 'M'; buf[1] = 'Z';
    buf[0x3C] = 0x40;
    buf[0x40] = 'P'; buf[0x41] = 'E';
    uint32_t off = 0;
    assert(parse_pe_sig(buf, sizeof buf, &off) == 0);
    assert(off == 0x40);
    puts("06-01 OK");
    return 0;
}
