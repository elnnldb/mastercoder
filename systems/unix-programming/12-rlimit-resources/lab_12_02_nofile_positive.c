/*
 * Lab 12-02 — nofile positive
 *
 * WHY: NOFILE soft limit must be positive for servers.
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

static int nofile_ok(rlim_t soft) { return soft > 0; }
int main(void) {
    assert(nofile_ok(1024));
    assert(!nofile_ok(0));
    puts("12-02 OK");
    return 0;
}
