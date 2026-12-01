/*
 * Lab 14-01 — exit code
 *
 * WHY: Normal exit encodes an 8-bit code in status.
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
#include <sys/wait.h>
#include <sys/stat.h>
#include <sys/types.h>
#include <time.h>
#include <unistd.h>
#include <stdint.h>

/* Host model of WEXITSTATUS without depending on real wait. */
static int exit_code(int status_byte) { return status_byte & 0xff; }
int main(void) {
    assert(exit_code(0) == 0);
    assert(exit_code(42) == 42);
    puts("14-01 OK");
    return 0;
}
