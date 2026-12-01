/*
 * Lab 08-02 — Memory order sketch
 *
 * WHY: Release/acquire pairs publish data; relaxed does not synchronize.
 *
 * WORKED EXAMPLE: Teaching model: flag publish with release; reader acquire sees data.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdio.h>
#include <stdatomic.h>

typedef struct {
    int data;
    atomic_int ready; /* 0/1 */
} Slot;

void publish(Slot *s, int v) {
    s->data = v;
    atomic_store_explicit(&s->ready, 1, memory_order_release);
}

int try_consume(Slot *s, int *out) {
    if (atomic_load_explicit(&s->ready, memory_order_acquire) == 0)
        return 0;
    *out = s->data;
    return 1;
}

int main(void) {
    Slot s;
    s.data = 0;
    atomic_init(&s.ready, 0);
    int out = -1;
    assert(!try_consume(&s, &out));
    publish(&s, 42);
    assert(try_consume(&s, &out) && out == 42);
    puts("08-02 OK");
    return 0;
}

