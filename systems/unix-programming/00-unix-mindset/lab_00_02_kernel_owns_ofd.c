/*
 * Lab 00-02 — kernel owns OFD
 *
 * WHY: Open file description lives in the kernel; user holds an index.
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

typedef enum { USER_FD=0, KERNEL_OFD } owner_t;
static int ownership_ok(owner_t who) { return who == KERNEL_OFD; }
int main(void) {
    assert(ownership_ok(KERNEL_OFD));
    assert(!ownership_ok(USER_FD));
    puts("00-02 OK");
    return 0;
}
