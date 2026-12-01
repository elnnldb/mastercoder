/*
 * Lab 11-02 — opt is flag
 *
 * WHY: Short options are letters; operands follow options.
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

static int is_short_opt(const char *a) {
    return a && a[0] == '-' && a[1] != '\0' && a[1] != '-';
}
int main(void) {
    assert(is_short_opt("-a"));
    assert(!is_short_opt("--long"));
    assert(!is_short_opt("file"));
    puts("11-02 OK");
    return 0;
}
