/*
 * Lab 10-01 — Hardfault capture sketch
 *
 * WHY: A reset without a dump wastes a field failure; capture PC/LR/PSR minimally.
 *
 * WORKED EXAMPLE: fault stub saves a frame; main reads sticky copy.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>
#include "sim/sim.h"

typedef struct {
    uint32_t r0, r1, r2, r3;
    uint32_t r12, lr, pc, psr;
    int valid;
} fault_frame_t;

static fault_frame_t last_fault;

void hardfault_capture(const fault_frame_t *frame) {
    /* WHY: copy quickly; never malloc in a fault handler. */
    last_fault = *frame;
    last_fault.valid = 1;
}

int fault_has_record(void) {
    return last_fault.valid;
}

uint32_t fault_pc(void) {
    return last_fault.pc;
}

int main(void) {
    sim_reset_all();
    memset(&last_fault, 0, sizeof(last_fault));
    fault_frame_t f = {1, 2, 3, 4, 0xC, 0xFFFFFFFD, 0x08001234, 0x21000000, 0};
    hardfault_capture(&f);
    assert(fault_has_record());
    assert(fault_pc() == 0x08001234u);
    puts("10-01 OK");
    return 0;
}
