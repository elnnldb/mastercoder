/*
 * Lab 11-01 — Vector table / reset handler mental model
 *
 * WHY: Boot failures are often wrong VTOR / stack pointer / reset vector.
 *
 * WORKED EXAMPLE: table[0]=MSP, table[1]=Reset_Handler; "boot" calls reset.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdint.h>
#include <stdio.h>
#include "sim/sim.h"

static uint32_t msp;
static int app_started;

static void reset_handler(void) {
    app_started = 1;
}

typedef void (*vector_fn)(void);

typedef struct {
    uint32_t initial_sp;
    vector_fn reset;
} vector_table_t;

void boot_from(const vector_table_t *vt) {
    msp = vt->initial_sp;
    vt->reset();
}

int main(void) {
    sim_reset_all();
    app_started = 0;
    vector_table_t vt = {0x20020000u, reset_handler};
    boot_from(&vt);
    assert(msp == 0x20020000u);
    assert(app_started == 1);
    puts("11-01 OK");
    return 0;
}
