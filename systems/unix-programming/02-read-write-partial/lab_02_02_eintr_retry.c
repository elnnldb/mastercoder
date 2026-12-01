/*
 * Lab 02-02 — EINTR retry
 *
 * WHY: EINTR means retry the call; it is not a hard failure.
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

static int should_retry(int err) { return err == EINTR; }
int main(void) {
    assert(should_retry(EINTR));
    assert(!should_retry(EIO));
    puts("02-02 OK");
    return 0;
}
