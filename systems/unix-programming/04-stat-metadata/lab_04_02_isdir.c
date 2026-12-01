/*
 * Lab 04-02 — is directory
 *
 * WHY: S_ISDIR tests directory type bits.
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

static int is_dir(mode_t m) { return S_ISDIR(m); }
int main(void) {
    assert(is_dir(S_IFDIR | 0755));
    assert(!is_dir(S_IFREG | 0644));
    puts("04-02 OK");
    return 0;
}
