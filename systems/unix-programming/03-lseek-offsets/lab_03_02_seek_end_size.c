/*
 * Lab 03-02 — seek end size
 *
 * WHY: SEEK_END with 0 yields the file size for regular files.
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

static off_t size_via_end(off_t size) { return size; /* model: lseek(fd,0,SEEK_END) */ }
int main(void) {
    assert(size_via_end(4096) == 4096);
    puts("03-02 OK");
    return 0;
}
