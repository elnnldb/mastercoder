/*
 * Lab 05-02 — realloc grow / shrink
 *
 * WHY: Dynamic arrays must grow geometrically and handle realloc failure without leaking the old buffer.
 *
 * WORKED EXAMPLE: IntBuf push grows; shrink; clear frees.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

typedef struct {
    int *data;
    size_t len;
    size_t cap;
} IntBuf;

void ib_init(IntBuf *b) {
    b->data = NULL;
    b->len = 0;
    b->cap = 0;
}

void ib_free(IntBuf *b) {
    free(b->data);
    b->data = NULL;
    b->len = b->cap = 0;
}

int ib_push(IntBuf *b, int v) {
    if (b->len == b->cap) {
        size_t ncap = b->cap ? b->cap * 2 : 4;
        int *nd = realloc(b->data, ncap * sizeof *nd);
        /* WHY: on failure, b->data is still valid — do not overwrite with NULL. */
        if (!nd) {
            return -1;
        }
        b->data = nd;
        b->cap = ncap;
    }
    b->data[b->len++] = v;
    return 0;
}

int ib_sum(const IntBuf *b) {
    int s = 0;
    for (size_t i = 0; i < b->len; i++) {
        s += b->data[i];
    }
    return s;
}

int main(void) {
    IntBuf b;
    ib_init(&b);
    for (int i = 1; i <= 10; i++) {
        assert(ib_push(&b, i) == 0);
    }
    assert(b.len == 10);
    assert(b.cap >= 10);
    assert(ib_sum(&b) == 55);
    ib_free(&b);
    assert(b.data == NULL);

    puts("05-02 OK");
    return 0;
}
