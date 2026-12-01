/*
 * Lab 02-02 — False sharing sketch
 *
 * WHY: Model 'same line' when addresses fall in same CACHE_LINE bucket.
 *
 * WORKED EXAMPLE: addr 0 and 32 share; 0 and 64 do not.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdint.h>
#include <stdio.h>

enum { CACHE_LINE = 64 };

int same_cache_line(uintptr_t a, uintptr_t b) {
    return (a / CACHE_LINE) == (b / CACHE_LINE);
}

int main(void) {
    assert(same_cache_line(0, 32));
    assert(!same_cache_line(0, 64));
    assert(same_cache_line(100, 120));
    puts("02-02 OK");
    return 0;
}

