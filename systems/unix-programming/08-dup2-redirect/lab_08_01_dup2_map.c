/*
 * Lab 08-01 — dup2 map
 *
 * WHY: After dup2, newfd aliases oldfd's open file description.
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

static int aliases(int oldfd, int newfd, int mapped_new) {
    return mapped_new == newfd && oldfd >= 0 && newfd >= 0;
}
int main(void) {
    assert(aliases(3, 1, 1));
    puts("08-01 OK");
    return 0;
}
