/*
 * Lab 20-02 — time wait budget
 *
 * WHY: TIME-WAIT has a positive hold budget (2MSL sketch).
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdio.h>
static int time_wait_ok(unsigned hold_ms, unsigned msl_ms) {
    return hold_ms >= 2u * msl_ms && msl_ms > 0;
}
int main(void) {
    assert(time_wait_ok(120000, 60000));
    assert(!time_wait_ok(1000, 60000));
    puts("20-02 OK");
    return 0;
}

