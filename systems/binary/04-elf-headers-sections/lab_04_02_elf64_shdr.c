/*
 * Lab 04-02 — ELF64 section header sketch
 *
 * WHY: Sections are a table — walk sh_name/sh_type/sh_offset.
 *
 * WORKED EXAMPLE: find SHT_PROGBITS count.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>

#define SHT_PROGBITS 1
#define SHT_STRTAB 3

typedef struct {
    uint32_t name;
    uint32_t type;
    uint64_t offset;
    uint64_t size;
} shdr_t;

int load_shdr(const uint8_t *p, shdr_t *s) {
    s->name = (uint32_t)(p[0] | (p[1]<<8) | (p[2]<<16) | (p[3]<<24));
    s->type = (uint32_t)(p[4] | (p[5]<<8) | (p[6]<<16) | (p[7]<<24));
    s->offset = 0; s->size = 0;
    for (int i = 0; i < 8; i++) s->offset |= (uint64_t)p[24 + i] << (8*i);
    for (int i = 0; i < 8; i++) s->size |= (uint64_t)p[32 + i] << (8*i);
    return 0;
}

int count_progbits(const uint8_t *table, int n) {
    int c = 0;
    for (int i = 0; i < n; i++) {
        shdr_t s;
        load_shdr(table + i * 64, &s);
        if (s.type == SHT_PROGBITS) c++;
    }
    return c;
}

int main(void) {
    uint8_t tab[128]; memset(tab, 0, sizeof tab);
    tab[4] = SHT_PROGBITS;
    tab[64 + 4] = SHT_STRTAB;
    assert(count_progbits(tab, 2) == 1);
    puts("04-02 OK");
    return 0;
}
