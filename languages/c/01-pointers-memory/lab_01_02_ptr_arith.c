/*
 * Lab 01-02 — Pointer arithmetic & aliasing
 *
 * WHY: Walking memory with typed pointers is how C implements arrays — off-by-one here is security-critical.
 *
 * WORKED EXAMPLE: sum_range over int[5]; find_byte finds 'c' in "abc".
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stddef.h>
#include <stdio.h>
#include <string.h>

/* Sum n ints starting at p. */
int sum_n(const int *p, size_t n) {
    int s = 0;
    /* p+i advances by i ints, not bytes — that is the type's job. */
    for (size_t i = 0; i < n; i++) {
        s += *(p + i);
    }
    return s;
}

/* Find first occurrence of byte c in [buf, buf+n). Return index or -1. */
int find_byte(const unsigned char *buf, size_t n, unsigned char c) {
    for (size_t i = 0; i < n; i++) {
        if (buf[i] == c) {
            return (int)i;
        }
    }
    return -1;
}

/* Set every element via pointer walk (end is one-past-last — legal to compute, not to deref). */
void fill_range(int *begin, int *end, int v) {
    for (int *p = begin; p != end; p++) {
        *p = v;
    }
}

int main(void) {
    int xs[] = {1, 2, 3, 4, 5};
    assert(sum_n(xs, 5) == 15);

    const char *s = "abc";
    assert(find_byte((const unsigned char *)s, 3, 'c') == 2);
    assert(find_byte((const unsigned char *)s, 3, 'z') == -1);

    int ys[4];
    fill_range(ys, ys + 4, 9);
    assert(ys[0] == 9 && ys[3] == 9);

    puts("01-02 OK");
    return 0;
}
