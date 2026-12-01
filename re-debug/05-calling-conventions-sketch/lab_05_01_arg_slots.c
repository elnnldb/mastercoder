/*
 * Lab 05-01 — Calling convention arg slots
 *
 * WHY: Toy ABI: first 4 args in regs, rest on stack.
 *
 * WORKED EXAMPLE: Classify arg index → reg or stack offset.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdio.h>

typedef enum { LOC_REG, LOC_STACK } loc_t;
typedef struct { loc_t kind; int idx; } argloc_t;

argloc_t where(int argi) {
    argloc_t a;
    if (argi < 4) { a.kind = LOC_REG; a.idx = argi; }
    else { a.kind = LOC_STACK; a.idx = (argi - 4) * 8; }
    return a;
}

int main(void) {
    argloc_t a0 = where(0);
    assert(a0.kind == LOC_REG && a0.idx == 0);
    argloc_t a5 = where(5);
    assert(a5.kind == LOC_STACK && a5.idx == 8);
    puts("05-01 OK");
    return 0;
}
