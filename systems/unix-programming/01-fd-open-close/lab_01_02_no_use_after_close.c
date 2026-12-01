/*
 * Lab 01-02 — no use after close
 *
 * WHY: After close, the FD number must not be treated as live.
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

static int live_after_close(int closed) { return !closed; }
int main(void) {
    assert(!live_after_close(1));
    assert(live_after_close(0));
    puts("01-02 OK");
    return 0;
}
