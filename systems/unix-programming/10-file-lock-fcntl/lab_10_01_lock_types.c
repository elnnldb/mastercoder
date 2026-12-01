/*
 * Lab 10-01 — lock types
 *
 * WHY: Read and write locks are distinct lock types.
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

typedef enum { RDLCK=0, WRLCK, UNLCK } lk_t;
static int valid_lk(lk_t t) { return t == RDLCK || t == WRLCK || t == UNLCK; }
int main(void) {
    assert(valid_lk(RDLCK));
    assert(valid_lk(WRLCK));
    assert(!valid_lk((lk_t)9));
    puts("10-01 OK");
    return 0;
}
