/*
 * Lab 00-01 — fd is int
 *
 * WHY: FDs are small non-negative ints; negative means error.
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

static int fd_ok(int fd) { return fd >= 0; }
int main(void) {
    assert(fd_ok(0));
    assert(fd_ok(2));
    assert(!fd_ok(-1));
    puts("00-01 OK");
    return 0;
}
