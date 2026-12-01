/*
 * Lab 09-01 — Toy ISA decode
 *
 * WHY: Disasm is pattern match on opcodes — start with a tiny ISA.
 *
 * WORKED EXAMPLE: decode MOV/ADD/JMP encodings.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>

typedef enum { OP_MOV = 1, OP_ADD = 2, OP_JMP = 3, OP_BAD = 0 } op_t;
typedef struct { op_t op; uint8_t rd, rs; int8_t imm; } inst_t;

int decode(uint16_t w, inst_t *i) {
    uint8_t opc = (w >> 12) & 0xF;
    i->rd = (w >> 8) & 0xF;
    i->rs = (w >> 4) & 0xF;
    i->imm = (int8_t)(w & 0xFF);
    if (opc == 1) { i->op = OP_MOV; return 0; }
    if (opc == 2) { i->op = OP_ADD; return 0; }
    if (opc == 3) { i->op = OP_JMP; return 0; }
    i->op = OP_BAD;
    return -1;
}

int main(void) {
    inst_t i;
    assert(decode(0x1120, &i) == 0 && i.op == OP_MOV && i.rd == 1 && i.rs == 2);
    assert(decode(0x2345, &i) == 0 && i.op == OP_ADD);
    assert(decode(0x30FE, &i) == 0 && i.op == OP_JMP && i.imm == (int8_t)0xFE);
    assert(decode(0xF000, &i) != 0);
    puts("09-01 OK");
    return 0;
}
