/*
 * Lab 08-01 — Cooperative task scheduler sketch
 *
 * WHY: Bare-metal "superloops" become unmaintainable; cooperative tasks structure work.
 *
 * WORKED EXAMPLE: two tasks yield; tick orders runnable set.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdint.h>
#include <stdio.h>
#include "sim/sim.h"

typedef void (*task_fn)(void);

typedef struct {
    task_fn fn;
    int ready;
    unsigned ran;
} task_t;

static task_t tasks[2];

void task_yield_schedule(void) {
    for (int i = 0; i < 2; i++) {
        if (tasks[i].ready && tasks[i].fn) {
            tasks[i].ready = 0;
            tasks[i].fn();
            tasks[i].ran++;
        }
    }
}

static unsigned order;
static void task_a(void) { order = order * 10 + 1; }
static void task_b(void) { order = order * 10 + 2; }

int main(void) {
    sim_reset_all();
    order = 0;
    tasks[0] = (task_t){task_a, 1, 0};
    tasks[1] = (task_t){task_b, 1, 0};
    task_yield_schedule();
    assert(order == 12);
    assert(tasks[0].ran == 1 && tasks[1].ran == 1);
    tasks[1].ready = 1;
    task_yield_schedule();
    assert(order == 122);
    puts("08-01 OK");
    return 0;
}
