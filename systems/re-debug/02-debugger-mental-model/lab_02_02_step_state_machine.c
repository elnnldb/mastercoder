/*
 * Lab 02-02 — Step / continue state machine
 *
 * WHY: Debugger modes: run, step, stop — model as a state machine.
 *
 * WORKED EXAMPLE: Transitions on step/continue/hit.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdio.h>

typedef enum { ST_STOP, ST_RUN, ST_STEP } dbg_t;

dbg_t on_continue(dbg_t s) { (void)s; return ST_RUN; }
dbg_t on_step(dbg_t s) { (void)s; return ST_STEP; }
dbg_t on_bp_hit(dbg_t s) { (void)s; return ST_STOP; }
dbg_t on_step_done(dbg_t s) { return s == ST_STEP ? ST_STOP : s; }

int main(void) {
    dbg_t s = ST_STOP;
    s = on_continue(s); assert(s == ST_RUN);
    s = on_bp_hit(s); assert(s == ST_STOP);
    s = on_step(s); assert(s == ST_STEP);
    s = on_step_done(s); assert(s == ST_STOP);
    puts("02-02 OK");
    return 0;
}
