/*
 * Lab 12-01 — Overflow pattern detection
 *
 * WHY: Detect unsafe copy patterns in a tiny IR — lab detection, not exploits.
 *
 * WORKED EXAMPLE: flag memcpy without bounds check flag.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdio.h>
#include <string.h>

typedef struct {
    const char *fn;
    int has_dst_cap;
    int uses_raw_memcpy;
} call_t;

int overflow_risk(const call_t *c) {
    if (c->uses_raw_memcpy && !c->has_dst_cap) return 1;
    return 0;
}

int main(void) {
    call_t bad = {"memcpy", 0, 1};
    call_t ok = {"memcpy", 1, 1};
    call_t other = {"copy_s", 0, 0};
    assert(overflow_risk(&bad) == 1);
    assert(overflow_risk(&ok) == 0);
    assert(overflow_risk(&other) == 0);
    puts("12-01 OK");
    return 0;
}
