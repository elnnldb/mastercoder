/*
 * Lab 00-01 — Flash / RAM / stack mental model
 *
 * WHY: Production faults often come from "where does this live?" mistakes —
 * huge locals, const mutation assumptions, or confusing address spaces.
 *
 * WORKED EXAMPLE: classify pointers into flash-like (const static), RAM (static/mutable), stack (auto).
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdint.h>
#include <stdio.h>
#include "sim/sim.h"

/* Simulated "flash" const table — on target this would be in .rodata / flash. */
static const uint32_t FLASH_TABLE[4] = {0x11111111u, 0x22222222u, 0x33333333u, 0x44444444u};

/* Simulated RAM globals. */
static uint32_t ram_counter;
static uint8_t ram_buf[16];

typedef enum { REGION_FLASH = 1, REGION_RAM = 2, REGION_STACK = 3 } region_t;

region_t classify_ptr(const void *p, const void *stack_marker) {
    /* WHY: Host has one flat address space; we classify by known object ranges. */
    uintptr_t a = (uintptr_t)p;
    uintptr_t f0 = (uintptr_t)&FLASH_TABLE[0];
    uintptr_t f1 = (uintptr_t)&FLASH_TABLE[4];
    if (a >= f0 && a < f1) {
        return REGION_FLASH;
    }
    uintptr_t r0 = (uintptr_t)&ram_counter;
    uintptr_t r1 = (uintptr_t)(ram_buf + sizeof(ram_buf));
    if ((a >= r0 && a < r0 + sizeof(ram_counter)) || (a >= (uintptr_t)ram_buf && a < r1)) {
        return REGION_RAM;
    }
    /* Stack heuristic: near the caller's stack marker (same frame / nearby). */
    uintptr_t s = (uintptr_t)stack_marker;
    if (a + 4096 > s && a < s + 4096) {
        return REGION_STACK;
    }
    return REGION_RAM; /* other statics still RAM-ish on host */
}

size_t stack_frame_bytes(void) {
    /* Demonstrate a large automatic array cost — keep modest for host safety. */
    uint8_t scratch[256];
    scratch[0] = 1;
    scratch[255] = 2;
    return sizeof(scratch);
}

int main(void) {
    sim_reset_all();
    uint8_t stack_local = 0;
    assert(classify_ptr(&FLASH_TABLE[2], &stack_local) == REGION_FLASH);
    assert(classify_ptr(&ram_counter, &stack_local) == REGION_RAM);
    assert(classify_ptr(ram_buf + 3, &stack_local) == REGION_RAM);
    assert(classify_ptr(&stack_local, &stack_local) == REGION_STACK);
    assert(stack_frame_bytes() == 256);
    ram_counter = 7;
    assert(ram_counter == 7);
    assert(FLASH_TABLE[0] == 0x11111111u);
    puts("00-01 OK");
    return 0;
}
