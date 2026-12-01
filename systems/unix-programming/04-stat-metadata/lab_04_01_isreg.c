/*
 * Lab 04-01 — is regular
 *
 * WHY: S_ISREG tests regular-file type bits.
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

static int is_reg(mode_t m) { return S_ISREG(m); }
int main(void) {
    assert(is_reg(S_IFREG | 0644));
    assert(!is_reg(S_IFDIR | 0755));
    puts("04-01 OK");
    return 0;
}
