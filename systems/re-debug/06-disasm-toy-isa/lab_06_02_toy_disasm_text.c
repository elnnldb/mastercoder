/*
 * Lab 06-02 — Toy disasm text
 *
 * WHY: Format decoded instructions for humans.
 *
 * WORKED EXAMPLE: Emit 'add r1, r2'.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdio.h>
#include <string.h>

typedef enum { OP_ADD=3, OP_JMP=4 } op_t;
typedef struct { op_t op; int rd, rs; int imm; } inst_t;

int format_inst(const inst_t *i, char *out, size_t n) {
    if (i->op == OP_ADD)
        return snprintf(out, n, "add r%d, r%d", i->rd, i->rs);
    if (i->op == OP_JMP)
        return snprintf(out, n, "jmp %+d", i->imm);
    return -1;
}

int main(void) {
    char buf[32];
    inst_t a = {OP_ADD, 1, 2, 0};
    assert(format_inst(&a, buf, sizeof buf) > 0);
    assert(strcmp(buf, "add r1, r2") == 0);
    inst_t j = {OP_JMP, 0, 0, -4};
    assert(format_inst(&j, buf, sizeof buf) > 0);
    assert(strcmp(buf, "jmp -4") == 0);
    puts("06-02 OK");
    return 0;
}
