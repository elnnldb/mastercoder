/*
 * Lab 02-02 — Debounce sketch over portable GPIO read
 *
 * WHY: Mechanical switches chatter; treating every edge as truth causes false events.
 *
 * WORKED EXAMPLE: require STABLE_N identical samples separated by tick advances.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdint.h>
#include <stdio.h>
#include "sim/sim.h"

#define STABLE_N 3

typedef int (*gpio_get_fn)(unsigned pin);

static const int g_script[] = {0, 1, 0, 1, 1, 1};
static size_t g_idx;

static int scripted_get(unsigned pin) {
    (void)pin;
    size_t n = sizeof(g_script) / sizeof(g_script[0]);
    int v = g_script[g_idx < n ? g_idx : n - 1];
    if (g_idx + 1 < n) {
        g_idx++;
    }
    return v;
}

int debounce_read(gpio_get_fn get, unsigned pin) {
    /* WHY: inject get() so the same debounce works on sim or real HAL. */
    int last = get(pin);
    int stable = 1;
    for (;;) {
        sim_systick_advance(1);
        int now = get(pin);
        if (now == last) {
            stable++;
            if (stable >= STABLE_N) {
                return now;
            }
        } else {
            last = now;
            stable = 1;
        }
        if (sim_systick_now() > 1000) {
            return last;
        }
    }
}

int main(void) {
    sim_reset_all();
    g_idx = 0;
    assert(debounce_read(scripted_get, 0) == 1);
    puts("02-02 OK");
    return 0;
}
