/*
 * Lab 05-01 — Symbol table sketch
 *
 * WHY: Symbols bind names to values — parse a tiny sym row.
 *
 * WORKED EXAMPLE: decode name/value/bind.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>

typedef struct {
    uint32_t name_off;
    uint8_t info;
    uint64_t value;
} sym_t;

int parse_sym(const uint8_t *p, sym_t *s) {
    s->name_off = (uint32_t)(p[0]| (p[1]<<8)|(p[2]<<16)|(p[3]<<24));
    s->info = p[4];
    s->value = 0;
    for (int i = 0; i < 8; i++) s->value |= (uint64_t)p[8 + i] << (8*i);
    return 0;
}

uint8_t sym_bind(uint8_t info) { return info >> 4; }

int main(void) {
    uint8_t row[24]; memset(row, 0, sizeof row);
    row[0] = 10; /* name */
    row[4] = (1 << 4) | 1; /* global + object */
    row[8] = 0x40;
    sym_t s;
    parse_sym(row, &s);
    assert(s.name_off == 10);
    assert(sym_bind(s.info) == 1);
    assert(s.value == 0x40);
    puts("05-01 OK");
    return 0;
}
