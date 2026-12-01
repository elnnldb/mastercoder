/*
 * Lab 01-01 — Pointer basics & swap
 *
 * WHY: Call-by-value means you must pass addresses to mutate caller's objects — the core C mental model.
 *
 * WORKED EXAMPLE: swap(&a,&b) exchanges; write_through sets *out.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdio.h>

void swap_int(int *a, int *b) {
    /* WHY: we need the addresses; swapping copies of a and b would be a no-op for the caller. */
    int tmp = *a;
    *a = *b;
    *b = tmp;
}

/* Write v through out; return 0 on success, -1 if out is NULL. */
int write_through(int *out, int v) {
    if (!out) {
        return -1;
    }
    *out = v;
    return 0;
}

/* Return the address of the larger of *a and *b (stable on ties: a). */
const int *max_ptr(const int *a, const int *b) {
    /* Compare values; return one of the input pointers — no temporaries. */
    return (*a >= *b) ? a : b;
}

int main(void) {
    int x = 3, y = 7;
    swap_int(&x, &y);
    assert(x == 7 && y == 3);

    int z = 0;
    assert(write_through(&z, 42) == 0);
    assert(z == 42);
    assert(write_through(NULL, 1) == -1);

    int a = 10, b = 20;
    assert(*max_ptr(&a, &b) == 20);
    assert(max_ptr(&a, &b) == &b);

    puts("01-01 OK");
    return 0;
}
