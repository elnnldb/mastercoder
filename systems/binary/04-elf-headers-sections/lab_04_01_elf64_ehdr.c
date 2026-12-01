/*
 * Lab 04-01 — ELF64 Ehdr parse
 *
 * WHY: Executables start with EI_MAG and e_machine — parse on host.
 *
 * WORKED EXAMPLE: validate magic + class + machine.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>

typedef struct {
    uint8_t mag[4];
    uint8_t clas; /* 2=64 */
    uint8_t data; /* 1=LE */
    uint16_t machine;
    uint64_t entry;
} elf64_ehdr_view_t;

int parse_elf64_ehdr(const uint8_t *p, size_t n, elf64_ehdr_view_t *o) {
    if (n < 64) return -1;
    if (p[0] != 0x7F || p[1] != 'E' || p[2] != 'L' || p[3] != 'F') return -1;
    o->mag[0]=p[0]; o->mag[1]=p[1]; o->mag[2]=p[2]; o->mag[3]=p[3];
    o->clas = p[4]; o->data = p[5];
    if (o->clas != 2 || o->data != 1) return -1;
    o->machine = (uint16_t)(p[18] | (p[19] << 8));
    o->entry = 0;
    for (int i = 0; i < 8; i++) o->entry |= (uint64_t)p[24 + i] << (8 * i);
    return 0;
}

int main(void) {
    uint8_t e[64]; memset(e, 0, sizeof e);
    e[0]=0x7F; e[1]='E'; e[2]='L'; e[3]='F'; e[4]=2; e[5]=1; e[6]=1;
    e[18]=0x3E; e[19]=0x00; /* EM_X86_64 */
    e[24]=0x78; e[25]=0x56; e[26]=0x34; e[27]=0x12;
    elf64_ehdr_view_t v;
    assert(parse_elf64_ehdr(e, sizeof e, &v) == 0);
    assert(v.machine == 0x3E);
    assert(v.entry == 0x12345678ull);
    puts("04-01 OK");
    return 0;
}
