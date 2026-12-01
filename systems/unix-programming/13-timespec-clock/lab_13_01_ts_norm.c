/*
 * Lab 13-01 — ts normalize
 *
 * WHY: tv_nsec must be in [0, 1e9).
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

static int ts_ok(long sec, long nsec) {
    return sec >= 0 && nsec >= 0 && nsec < 1000000000L;
}
int main(void) {
    assert(ts_ok(1, 0));
    assert(!ts_ok(1, 1000000000L));
    puts("13-01 OK");
    return 0;
}
