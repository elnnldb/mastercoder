/*
 * Lab 03-01 — seek set
 *
 * WHY: SEEK_SET places the offset at an absolute position.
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

static off_t after_seek_set(off_t pos) { return pos; }
int main(void) {
    assert(after_seek_set(100) == 100);
    assert(after_seek_set(0) == 0);
    puts("03-01 OK");
    return 0;
}
