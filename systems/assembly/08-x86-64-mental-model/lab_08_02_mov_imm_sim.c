/*
 * Lab 08-02 — Simulate mov r64, imm32 zero-extend (toy ISA)
 */
#include <assert.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>

typedef struct {
    uint64_t rax, rcx, rdx, rbx;
} regs_t;

int sim_mov_imm32(regs_t *r, int reg_id, uint32_t imm) {
    if (!r || reg_id < 0 || reg_id > 3) return -1;
    uint64_t v = (uint64_t)imm; /* zero-extend */
    switch (reg_id) {
    case 0: r->rax = v; break;
    case 1: r->rcx = v; break;
    case 2: r->rdx = v; break;
    case 3: r->rbx = v; break;
    }
    return 0;
}

int main(void) {
    regs_t r;
    memset(&r, 0xFF, sizeof r);
    assert(sim_mov_imm32(&r, 0, 0x11) == 0);
    assert(r.rax == 0x11);
    assert(sim_mov_imm32(&r, 1, 0xFFFFFFFF) == 0);
    assert(r.rcx == 0xFFFFFFFFu);
    assert(sim_mov_imm32(&r, 9, 1) != 0);
    puts("08-02 OK");
    return 0;
}
