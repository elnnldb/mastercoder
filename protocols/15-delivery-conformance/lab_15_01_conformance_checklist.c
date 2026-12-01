/*
 * Lab 15-01 — Conformance checklist gate
 *
 * WHY: Ship only when required protocol checks are green.
 *
 * WORKED EXAMPLE: framing + timeout + authn-shape must all pass.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdio.h>

typedef struct {
    int framing_ok;
    int timeout_ok;
    int authn_shape_ok;
} checklist_t;

static int release_ok(checklist_t c) {
    return c.framing_ok && c.timeout_ok && c.authn_shape_ok;
}

int main(void) {
    checklist_t good = {1, 1, 1};
    checklist_t bad = {1, 1, 0};
    assert(release_ok(good));
    assert(!release_ok(bad));
    puts("15-01 OK");
    return 0;
}
