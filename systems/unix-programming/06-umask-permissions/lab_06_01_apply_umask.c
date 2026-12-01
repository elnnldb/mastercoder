/*
 * Lab 06-01 — apply umask
 *
 * WHY: Final mode clears bits present in umask.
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

static mode_t apply_umask(mode_t req, mode_t mask) { return req & ~mask; }
int main(void) {
    assert(apply_umask(0666, 0022) == 0644);
    assert(apply_umask(0777, 0077) == 0700);
    puts("06-01 OK");
    return 0;
}
