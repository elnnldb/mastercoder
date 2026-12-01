/*
 * Lab 09-02 — cloexec bit
 *
 * WHY: FD_CLOEXEC closes the FD across exec.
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

static int has_cloexec(int fd_flags) { return (fd_flags & FD_CLOEXEC) != 0; }
int main(void) {
    assert(has_cloexec(FD_CLOEXEC));
    assert(!has_cloexec(0));
    puts("09-02 OK");
    return 0;
}
