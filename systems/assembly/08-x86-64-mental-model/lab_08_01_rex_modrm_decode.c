/*
 * Lab 08-01 — Decode REX + ModRM sketch (no native x86 exec)
 *
 * WHY: Read x86 dumps on an arm laptop via tables.
 */
#include <assert.h>
#include <stdint.h>
#include <stdio.h>

typedef struct {
    int has_rex;
    int rex_w;
    int mod;
    int reg;
    int rm;
} x86_prefix_t;

int decode_rex_modrm(const uint8_t *p, size_t n, x86_prefix_t *o) {
    if (!p || !o || n < 1) return -1;
    size_t i = 0;
    o->has_rex = 0;
    o->rex_w = 0;
    if ((p[i] & 0xF0) == 0x40) {
        o->has_rex = 1;
        o->rex_w = (p[i] >> 3) & 1;
        i++;
        if (i >= n) return -1;
    }
    if (i >= n) return -1;
    uint8_t modrm = p[i];
    o->mod = (modrm >> 6) & 3;
    o->reg = (modrm >> 3) & 7;
    o->rm = modrm & 7;
    return 0;
}

int main(void) {
    /* REX.W + ModRM: mod=3 reg=0 rm=0  → 48 C0 ... often with opcode between */
    uint8_t buf[] = {0x48, 0xC0}; /* treat second as ModRM for sketch */
    x86_prefix_t d;
    assert(decode_rex_modrm(buf, 2, &d) == 0);
    assert(d.has_rex == 1 && d.rex_w == 1);
    assert(d.mod == 3 && d.reg == 0 && d.rm == 0);
    uint8_t bare[] = {0xC3}; /* ret — no rex; we still parse as modrm sketch */
    assert(decode_rex_modrm(bare, 1, &d) == 0);
    assert(d.has_rex == 0);
    assert(decode_rex_modrm(bare, 0, &d) != 0);
    puts("08-01 OK");
    return 0;
}
