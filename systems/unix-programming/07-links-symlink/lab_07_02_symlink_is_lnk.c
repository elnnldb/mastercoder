/*
 * Lab 07-02 — symlink is lnk
 *
 * WHY: S_ISLNK detects a symbolic link from lstat mode.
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

static int is_lnk(mode_t m) { return S_ISLNK(m); }
int main(void) {
    assert(is_lnk(S_IFLNK | 0777));
    assert(!is_lnk(S_IFREG | 0644));
    puts("07-02 OK");
    return 0;
}
