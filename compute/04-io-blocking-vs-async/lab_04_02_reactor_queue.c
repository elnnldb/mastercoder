/*
 * Lab 04-02 — Reactor queue sketch
 *
 * WHY: Reactors queue ready events and dispatch handlers in order.
 *
 * WORKED EXAMPLE: push 3 events; drain invokes in FIFO order.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdio.h>
#include <string.h>

enum { QMAX = 8 };

typedef struct {
    int ids[QMAX];
    int head, tail, n;
} ReadyQ;

int q_push(ReadyQ *q, int id) {
    if (q->n >= QMAX) return -1;
    q->ids[q->tail] = id;
    q->tail = (q->tail + 1) % QMAX;
    q->n++;
    return 0;
}

int q_pop(ReadyQ *q, int *id) {
    if (q->n == 0) return -1;
    *id = q->ids[q->head];
    q->head = (q->head + 1) % QMAX;
    q->n--;
    return 0;
}

int main(void) {
    ReadyQ q;
    memset(&q, 0, sizeof q);
    assert(q_push(&q, 1) == 0);
    assert(q_push(&q, 2) == 0);
    assert(q_push(&q, 3) == 0);
    int id;
    assert(q_pop(&q, &id) == 0 && id == 1);
    assert(q_pop(&q, &id) == 0 && id == 2);
    assert(q_pop(&q, &id) == 0 && id == 3);
    assert(q_pop(&q, &id) == -1);
    puts("04-02 OK");
    return 0;
}

