/*
 * Lab 13-02 — mono for interval
 *
 * WHY: Use monotonic clocks for elapsed-time intervals.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <errno.h>
#include <fcntl.h>
#include <limits.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/stat.h>
#include <sys/types.h>
#include <time.h>
#include <unistd.h>
#include <stdint.h>

typedef enum { REALTIME=0, MONOTONIC } clock_kind;
static int interval_clock(clock_kind k) { return k == MONOTONIC; }
int main(void) {
    assert(interval_clock(MONOTONIC));
    assert(!interval_clock(REALTIME));
    puts("13-02 OK");
    return 0;
}
