/*
 * Lab 05-01 — skip dots
 *
 * WHY: Do not recurse into . or .. entries.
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

static int skip_name(const char *n) {
    return strcmp(n, ".") == 0 || strcmp(n, "..") == 0;
}
int main(void) {
    assert(skip_name("."));
    assert(skip_name(".."));
    assert(!skip_name("src"));
    puts("05-01 OK");
    return 0;
}
