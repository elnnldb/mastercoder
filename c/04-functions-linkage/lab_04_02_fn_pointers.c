/*
 * Lab 04-02 — Function pointers / callbacks
 *
 * WHY: Callbacks and strategy tables are how C plugins and qsort work — type the pointer correctly.
 *
 * WORKED EXAMPLE: apply op to array; fold with adder; dispatch by name.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdio.h>
#include <string.h>

typedef int (*binop_fn)(int, int);

int add(int a, int b) { return a + b; }
int mul(int a, int b) { return a * b; }

void map_inplace(int *a, size_t n, int (*fn)(int)) {
    for (size_t i = 0; i < n; i++) {
        a[i] = fn(a[i]);
    }
}

int times2(int x) { return x * 2; }

int fold(const int *a, size_t n, int init, binop_fn op) {
    int acc = init;
    for (size_t i = 0; i < n; i++) {
        acc = op(acc, a[i]);
    }
    return acc;
}

binop_fn lookup_op(const char *name) {
    /* Tiny strategy table — OCP without classes. */
    if (strcmp(name, "add") == 0) {
        return add;
    }
    if (strcmp(name, "mul") == 0) {
        return mul;
    }
    return NULL;
}

int main(void) {
    int xs[] = {1, 2, 3};
    map_inplace(xs, 3, times2);
    assert(xs[0] == 2 && xs[1] == 4 && xs[2] == 6);

    int ys[] = {1, 2, 3, 4};
    assert(fold(ys, 4, 0, add) == 10);
    assert(fold(ys, 4, 1, mul) == 24);

    binop_fn op = lookup_op("add");
    assert(op && op(2, 3) == 5);
    assert(lookup_op("nope") == NULL);

    puts("04-02 OK");
    return 0;
}
