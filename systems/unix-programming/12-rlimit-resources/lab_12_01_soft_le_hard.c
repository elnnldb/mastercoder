/*
 * Lab 12-01 — soft le hard
 *
 * WHY: Soft limit must not exceed hard limit.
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
#include <sys/resource.h>
#include <sys/stat.h>
#include <sys/types.h>
#include <time.h>
#include <unistd.h>
#include <stdint.h>

static int limits_ok(rlim_t soft, rlim_t hard) { return soft <= hard; }
int main(void) {
    assert(limits_ok(256, 1024));
    assert(!limits_ok(2000, 1024));
    puts("12-01 OK");
    return 0;
}
