/*
 * Lab 15-01 — Feature macros
 *
 * WHY: Compile-time features keep optional code out of constrained builds — document defaults.
 *
 * WORKED EXAMPLE: with FEATURE_STATS enabled vs disabled paths.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdio.h>

/* Simulate -DFEATURE_STATS=1 from the build system. */
#ifndef FEATURE_STATS
#define FEATURE_STATS 1
#endif

typedef struct {
    int calls;
} Stats;

#if FEATURE_STATS
static Stats g_stats;
void stats_hit(void) { g_stats.calls++; }
int stats_calls(void) { return g_stats.calls; }
#else
void stats_hit(void) {}
int stats_calls(void) { return -1; /* disabled sentinel */ }
#endif

int api_work(void) {
    stats_hit();
    return 42;
}

int main(void) {
    assert(api_work() == 42);
#if FEATURE_STATS
    assert(stats_calls() == 1);
    api_work();
    assert(stats_calls() == 2);
#else
    assert(stats_calls() == -1);
#endif
    puts("15-01 OK");
    return 0;
}
