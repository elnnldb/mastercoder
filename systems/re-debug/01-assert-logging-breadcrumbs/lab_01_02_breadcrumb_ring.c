/*
 * Lab 01-02 — Breadcrumb ring buffer
 *
 * WHY: Flight-recorder logs last N events for post-crash triage.
 *
 * WORKED EXAMPLE: Push events into a ring.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdio.h>
#include <string.h>

#define N 4
typedef struct { int code; } ev_t;
typedef struct { ev_t e[N]; int head; int count; } ring_t;

void ring_push(ring_t *r, int code) {
    r->e[r->head].code = code;
    r->head = (r->head + 1) % N;
    if (r->count < N) r->count++;
}

int ring_last(const ring_t *r) {
    if (r->count == 0) return -1;
    int i = (r->head - 1 + N) % N;
    return r->e[i].code;
}

int main(void) {
    ring_t r;
    memset(&r, 0, sizeof r);
    ring_push(&r, 1);
    ring_push(&r, 2);
    ring_push(&r, 3);
    ring_push(&r, 4);
    ring_push(&r, 5);
    assert(r.count == 4);
    assert(ring_last(&r) == 5);
    puts("01-02 OK");
    return 0;
}
