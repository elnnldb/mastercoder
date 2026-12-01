/*
 * Lab 03-02 — Core note PRSTATUS sketch
 *
 * WHY: Coredumps store thread state in notes — parse a synthetic blob.
 *
 * WORKED EXAMPLE: Extract signal and a register word.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>

typedef struct { int signo; uint64_t pc; } prstatus_t;

int parse_prstatus(const uint8_t *p, size_t n, prstatus_t *o) {
    if (n < 12) return -1;
    o->signo = (int)(p[0] | (p[1] << 8) | (p[2] << 16) | (p[3] << 24));
    o->pc = 0;
    for (int i = 0; i < 8; i++) o->pc |= (uint64_t)p[4 + i] << (8 * i);
    return 0;
}

int main(void) {
    uint8_t blob[12] = {11,0,0,0, 0x78,0x56,0x34,0x12,0,0,0,0}; /* SIGSEGV */
    prstatus_t s;
    assert(parse_prstatus(blob, sizeof blob, &s) == 0);
    assert(s.signo == 11 && s.pc == 0x12345678ull);
    puts("03-02 OK");
    return 0;
}
