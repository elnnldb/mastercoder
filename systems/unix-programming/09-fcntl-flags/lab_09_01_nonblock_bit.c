/*
 * Lab 09-01 — nonblock bit
 *
 * WHY: O_NONBLOCK is an open-file status flag.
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

static int has_nonblock(int fl) { return (fl & O_NONBLOCK) != 0; }
int main(void) {
    assert(has_nonblock(O_RDONLY | O_NONBLOCK));
    assert(!has_nonblock(O_RDONLY));
    puts("09-01 OK");
    return 0;
}
