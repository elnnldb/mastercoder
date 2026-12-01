/*
 * Lab 10-02 — Scheduler interleave sketch
 *
 * WHY: Heisenbugs appear under interleavings — enumerate tiny schedules.
 *
 * WORKED EXAMPLE: Count distinct outcomes of two increments.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdio.h>

/* Two threads each do: tmp=x; x=tmp+1; with one shared x.
 * Interleave as sequence of 0/1 steps (2 each). */
int run(const int *sched, int n) {
    int x = 0, t0 = 0, t1 = 0, c0 = 0, c1 = 0;
    for (int i = 0; i < n; i++) {
        if (sched[i] == 0) {
            if (c0 == 0) t0 = x;
            else x = t0 + 1;
            c0++;
        } else {
            if (c1 == 0) t1 = x;
            else x = t1 + 1;
            c1++;
        }
    }
    return x;
}

int main(void) {
    int s1[] = {0,0,1,1}; /* serial → 2 */
    int s2[] = {0,1,0,1}; /* lost update → 1 */
    assert(run(s1, 4) == 2);
    assert(run(s2, 4) == 1);
    puts("10-02 OK");
    return 0;
}
