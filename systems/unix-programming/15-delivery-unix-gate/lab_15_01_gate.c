/*
 * Lab 15-01 — gate
 *
 * WHY: All delivery gates must pass.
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

static int gate(int cloexec, int umask_sane, int nofile, int partial_io) {
    return cloexec && umask_sane && nofile && partial_io;
}
int main(void) {
    assert(gate(1, 1, 1, 1));
    assert(!gate(1, 1, 0, 1));
    puts("15-01 OK");
    return 0;
}
