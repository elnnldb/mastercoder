/*
 * Lab 08-01 — Atomic counter
 *
 * WHY: Atomics avoid data races on shared counters without full mutex.
 *
 * WORKED EXAMPLE: fetch_add across threads (single-threaded sketch still proves API).
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdio.h>
#include <stdatomic.h>

int main(void) {
    atomic_int counter = 0;
    for (int i = 0; i < 1000; i++) {
        atomic_fetch_add_explicit(&counter, 1, memory_order_relaxed);
    }
    assert(atomic_load(&counter) == 1000);
    puts("08-01 OK");
    return 0;
}

