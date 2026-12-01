/*
 * Lab 13-01 — Bench timer
 *
 * WHY: Measure with clock; run enough iters to beat timer noise.
 *
 * WORKED EXAMPLE: ns_per_op from total elapsed / iters.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdio.h>
#include <time.h>

static volatile int sink;

static void workload(int n) {
    int x = 0;
    for (int i = 0; i < n; i++) x += i;
    sink = x;
}

double ns_per_op(int iters, int inner) {
    struct timespec t0, t1;
    clock_gettime(CLOCK_MONOTONIC, &t0);
    for (int i = 0; i < iters; i++) workload(inner);
    clock_gettime(CLOCK_MONOTONIC, &t1);
    double ns = (t1.tv_sec - t0.tv_sec) * 1e9 + (t1.tv_nsec - t0.tv_nsec);
    return ns / (double)iters;
}

int main(void) {
    double ns = ns_per_op(100, 1000);
    assert(ns > 0);
    puts("13-01 OK");
    return 0;
}

