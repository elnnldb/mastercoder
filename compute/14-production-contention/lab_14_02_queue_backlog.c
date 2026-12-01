/*
 * Lab 14-02 — Queue backlog
 *
 * WHY: Backlog grows when ingress > egress. Detect SLO breach.
 *
 * WORKED EXAMPLE: depth += in - out; alert if depth > limit.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdio.h>

typedef struct { int depth; int limit; } Queue;

int step(Queue *q, int in, int out) {
    q->depth += in - out;
    if (q->depth < 0) q->depth = 0;
    return q->depth > q->limit;
}

int main(void) {
    Queue q = {0, 10};
    assert(!step(&q, 5, 2));
    assert(q.depth == 3);
    assert(step(&q, 20, 1));
    puts("14-02 OK");
    return 0;
}

