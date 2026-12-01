/*
 * Lab 08-02 — Mutex sketch + priority inversion note
 *
 * WHY: Low-priority task holding a lock blocks high-priority waiters (inversion).
 * Real RTOSes use priority inheritance — know why it exists.
 *
 * WORKED EXAMPLE: lock/unlock; detect inversion scenario counters.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdint.h>
#include <stdio.h>
#include "sim/sim.h"

typedef struct {
    int locked;
    int owner_prio;
    unsigned inversion_events;
} mutex_t;

static mutex_t m;

int mutex_lock(mutex_t *mx, int prio) {
    if (mx->locked) {
        /* High prio waiting while lower prio owns → inversion symptom. */
        if (prio > mx->owner_prio) {
            mx->inversion_events++;
        }
        return -1;
    }
    mx->locked = 1;
    mx->owner_prio = prio;
    return 0;
}

void mutex_unlock(mutex_t *mx) {
    mx->locked = 0;
    mx->owner_prio = 0;
}

int main(void) {
    sim_reset_all();
    m = (mutex_t){0};
    assert(mutex_lock(&m, 1) == 0); /* low prio owns */
    assert(mutex_lock(&m, 10) == -1); /* high prio blocked */
    assert(m.inversion_events == 1);
    /* NOTE: priority inheritance would boost owner to 10 until unlock. */
    mutex_unlock(&m);
    assert(mutex_lock(&m, 10) == 0);
    puts("08-02 OK");
    return 0;
}
