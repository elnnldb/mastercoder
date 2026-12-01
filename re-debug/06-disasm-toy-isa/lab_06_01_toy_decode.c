/*
 * Lab 06-01 — Toy ISA decode
 *
 * WHY: Disasm is opcode pattern match — self-contained toy ISA.
 *
 * WORKED EXAMPLE: Decode LOAD/STORE/ADD/JMP.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdint.h>
#include <stdio.h>

typedef enum { OP_LOAD=1, OP_STORE=2, OP_ADD=3, OP_JMP=4, OP_BAD=0 } op_t;
typedef struct { op_t op; uint8_t rd, rs; int8_t imm; } inst_t;

int decode(uint16_t w, inst_t *i) {
    uint8_t opc = (w >> 12) & 0xF;
    i->rd = (w >> 8) & 0xF;
    i->rs = (w >> 4) & 0xF;
    i->imm = (int8_t)(w & 0xFF);
    if (opc >= 1 && opc <= 4) { i->op = (op_t)opc; return 0; }
    i->op = OP_BAD;
    return -1;
}

int main(void) {
    inst_t i;
    assert(decode(0x1120, &i) == 0 && i.op == OP_LOAD && i.rd == 1);
    assert(decode(0x4005, &i) == 0 && i.op == OP_JMP && i.imm == 5);
    assert(decode(0xF000, &i) != 0);
    puts("06-01 OK");
    return 0;
}
