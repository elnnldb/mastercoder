/*
 * Lab 06-02 — owner rw
 *
 * WHY: Owner read+write is bits 0600.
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

static int owner_rw(mode_t m) { return (m & 0600) == 0600; }
int main(void) {
    assert(owner_rw(0644));
    assert(!owner_rw(0044));
    puts("06-02 OK");
    return 0;
}
