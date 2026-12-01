/*
 * Lab 08-02 — stdio fds
 *
 * WHY: stdin/out/err are FDs 0/1/2 by convention.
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

static int is_stdio(int fd) { return fd >= 0 && fd <= 2; }
int main(void) {
    assert(is_stdio(0) && is_stdio(1) && is_stdio(2));
    assert(!is_stdio(3));
    puts("08-02 OK");
    return 0;
}
