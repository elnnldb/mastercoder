/*
 * Lab 02-01 — Cache line pad
 *
 * WHY: False sharing happens when unrelated counters share a line.
 *
 * WORKED EXAMPLE: padded stride >= 64 keeps counters on separate lines.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stddef.h>
#include <stdio.h>
#include <stdint.h>

enum { CACHE_LINE = 64 };

typedef struct {
    int counter;
    char pad[CACHE_LINE - sizeof(int)];
} PaddedCounter;

int main(void) {
    assert(sizeof(PaddedCounter) >= CACHE_LINE);
    assert(offsetof(PaddedCounter, counter) == 0);
    /* Array of padded counters: adjacent elements are ≥ one line apart. */
    PaddedCounter arr[2];
    ptrdiff_t dist = (char *)&arr[1].counter - (char *)&arr[0].counter;
    assert(dist >= (ptrdiff_t)CACHE_LINE);
    puts("02-01 OK");
    return 0;
}

