/*
 * Lab 09-02 — Toy disasm text
 *
 * WHY: Human-readable disasm is a formatter over decode.
 *
 * WORKED EXAMPLE: format ADD r1,r2.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>

int disasm_line(uint16_t w, char *out, size_t max) {
    uint8_t opc = (w >> 12) & 0xF;
    uint8_t rd = (w >> 8) & 0xF;
    uint8_t rs = (w >> 4) & 0xF;
    int8_t imm = (int8_t)(w & 0xFF);
    if (opc == 1) return snprintf(out, max, "MOV r%u, r%u", rd, rs);
    if (opc == 2) return snprintf(out, max, "ADD r%u, r%u", rd, rs);
    if (opc == 3) return snprintf(out, max, "JMP %+d", (int)imm);
    return -1;
}

int main(void) {
    char buf[32];
    assert(disasm_line(0x2120, buf, sizeof buf) > 0);
    assert(strcmp(buf, "ADD r1, r2") == 0);
    assert(disasm_line(0x3005, buf, sizeof buf) > 0);
    assert(strcmp(buf, "JMP +5") == 0);
    puts("09-02 OK");
    return 0;
}
