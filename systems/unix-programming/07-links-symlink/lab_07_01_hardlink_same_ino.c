/*
 * Lab 07-01 — hardlink same ino
 *
 * WHY: Two hard links to the same file share st_ino.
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

static int same_inode(ino_t a, ino_t b) { return a == b && a != 0; }
int main(void) {
    assert(same_inode(42, 42));
    assert(!same_inode(1, 2));
    puts("07-01 OK");
    return 0;
}
