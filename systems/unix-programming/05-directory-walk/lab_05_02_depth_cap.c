/*
 * Lab 05-02 — depth cap
 *
 * WHY: Bound recursion depth to avoid runaway walks.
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

static int depth_ok(int depth, int max) { return depth >= 0 && depth <= max; }
int main(void) {
    assert(depth_ok(3, 8));
    assert(!depth_ok(9, 8));
    puts("05-02 OK");
    return 0;
}
