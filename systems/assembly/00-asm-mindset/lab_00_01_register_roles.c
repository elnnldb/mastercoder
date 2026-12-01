/*
 * Lab 00-01 — Register roles (AArch64 mental model)
 *
 * WHY: Before writing .S, know which registers are args, return, callee-saved.
 * WORKED EXAMPLE: Map role → canonical register name.
 * HARD MODE: Blank the tables and rebuild from AAPCS64 memory.
 */
#include <assert.h>
#include <stdio.h>
#include <string.h>

typedef enum { ROLE_ARG0, ROLE_ARG1, ROLE_RET, ROLE_FP, ROLE_LR, ROLE_SP, ROLE_CALLEE } role_t;

const char *reg_for_role(role_t r) {
    switch (r) {
    case ROLE_ARG0: return "x0";
    case ROLE_ARG1: return "x1";
    case ROLE_RET: return "x0";
    case ROLE_FP: return "x29";
    case ROLE_LR: return "x30";
    case ROLE_SP: return "sp";
    case ROLE_CALLEE: return "x19"; /* first callee-saved GPR */
    }
    return "?";
}

int main(void) {
    assert(strcmp(reg_for_role(ROLE_ARG0), "x0") == 0);
    assert(strcmp(reg_for_role(ROLE_ARG1), "x1") == 0);
    assert(strcmp(reg_for_role(ROLE_RET), "x0") == 0);
    assert(strcmp(reg_for_role(ROLE_FP), "x29") == 0);
    assert(strcmp(reg_for_role(ROLE_LR), "x30") == 0);
    assert(strcmp(reg_for_role(ROLE_SP), "sp") == 0);
    assert(strcmp(reg_for_role(ROLE_CALLEE), "x19") == 0);
    puts("00-01 OK");
    return 0;
}
