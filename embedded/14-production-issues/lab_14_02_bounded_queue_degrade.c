/*
 * Lab 14-02 — Bounded queue + graceful degrade
 *
 * WHY: Unbounded queues OOM; when full, drop oldest or reject with a metric.
 *
 * WORKED EXAMPLE: fixed ring; on overflow drop oldest and count.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdint.h>
#include <stdio.h>
#include "sim/sim.h"

#define QMAX 4

typedef struct {
    int data[QMAX];
    size_t head, tail, count;
    unsigned drops;
} bq_t;

static bq_t q;

int bq_push(int v) {
    if (q.count == QMAX) {
        /* degrade: drop oldest */
        q.tail = (q.tail + 1) % QMAX;
        q.count--;
        q.drops++;
    }
    q.data[q.head] = v;
    q.head = (q.head + 1) % QMAX;
    q.count++;
    return 0;
}

int bq_pop(int *v) {
    if (q.count == 0) {
        return -1;
    }
    *v = q.data[q.tail];
    q.tail = (q.tail + 1) % QMAX;
    q.count--;
    return 0;
}

int main(void) {
    sim_reset_all();
    q = (bq_t){0};
    for (int i = 0; i < 6; i++) {
        bq_push(i);
    }
    assert(q.drops == 2);
    assert(q.count == QMAX);
    int v = 0;
    assert(bq_pop(&v) == 0);
    assert(v == 2); /* 0 and 1 dropped */
    puts("14-02 OK");
    return 0;
}
