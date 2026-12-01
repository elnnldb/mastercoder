/*
 * Lab 02-01 — need loop
 *
 * WHY: Short counts require a loop to drain the request.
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

static int need_more(size_t got, size_t want) { return got < want; }
int main(void) {
    assert(need_more(3, 10));
    assert(!need_more(10, 10));
    puts("02-01 OK");
    return 0;
}
