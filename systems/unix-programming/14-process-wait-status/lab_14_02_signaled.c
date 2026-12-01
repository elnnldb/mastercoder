/*
 * Lab 14-02 — signaled
 *
 * WHY: Signal termination is distinct from exit().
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
#include <sys/wait.h>
#include <sys/stat.h>
#include <sys/types.h>
#include <time.h>
#include <unistd.h>
#include <stdint.h>

static int died_signal(int exited, int signaled) { return !exited && signaled; }
int main(void) {
    assert(died_signal(0, 1));
    assert(!died_signal(1, 0));
    puts("14-02 OK");
    return 0;
}
