/*
 * Lab 11-01 — Opaque handle
 *
 * WHY: Hiding layout lets you change representation without breaking callers — the C version of encapsulation.
 *
 * WORKED EXAMPLE: Counter create/inc/get/destroy.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdio.h>
#include <stdlib.h>

/* Public incomplete type — callers cannot sizeof or poke fields. */
typedef struct Counter Counter;

struct Counter {
    int value;
};

Counter *counter_create(int start) {
    Counter *c = malloc(sizeof *c);
    if (!c) {
        return NULL;
    }
    c->value = start;
    return c;
}

void counter_inc(Counter *c) {
    c->value++;
}

int counter_get(const Counter *c) {
    return c->value;
}

void counter_destroy(Counter *c) {
    free(c);
}

int main(void) {
    Counter *c = counter_create(10);
    assert(c);
    counter_inc(c);
    counter_inc(c);
    assert(counter_get(c) == 12);
    counter_destroy(c);

    puts("11-01 OK");
    return 0;
}
