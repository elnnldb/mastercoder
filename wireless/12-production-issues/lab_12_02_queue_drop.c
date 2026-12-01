/*
 * Lab 12-02 — TX queue drop policy
 *
 * WHY: Bounded radio queues must drop oldest or reject — pick and count.
 *
 * WORKED EXAMPLE: ring drop-oldest on overflow.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdint.h>
#include <stdio.h>
#include "sim/sim.h"

#define QMAX 4
static uint8_t q[QMAX];
static int head, tail, count, drops;

void q_reset(void) { head = tail = count = drops = 0; }

void q_push(uint8_t v) {
    if (count == QMAX) {
        head = (head + 1) % QMAX;
        count--;
        drops++;
    }
    q[tail] = v;
    tail = (tail + 1) % QMAX;
    count++;
}

int q_pop(uint8_t *v) {
    if (count == 0) return -1;
    *v = q[head];
    head = (head + 1) % QMAX;
    count--;
    return 0;
}

int main(void) {
    sim_reset_all();
    q_reset();
    for (uint8_t i = 1; i <= 5; i++) q_push(i);
    assert(drops == 1);
    uint8_t v;
    assert(q_pop(&v) == 0 && v == 2);
    puts("12-02 OK");
    return 0;
}
