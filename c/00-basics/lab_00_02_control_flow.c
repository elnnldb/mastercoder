/*
 * Lab 00-02 — Control flow & short-circuit
 *
 * WHY: Side effects in conditions are a classic footgun; experts know what does and does not evaluate.
 *
 * WORKED EXAMPLE: count_truthy skips zeros; short_circuit_demo never increments when left is false.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdio.h>

/* Count how many of the first n ints are non-zero. */
size_t count_truthy(const int *xs, size_t n) {
    size_t c = 0;
    for (size_t i = 0; i < n; i++) {
        if (xs[i]) {
            c++;
        }
    }
    return c;
}

/* Classify: negative / zero / positive using a single switch on sign. */
const char *sign_name(int x) {
    /* Multiplying comparisons into -1/0/1 keeps switch exhaustive for our domain. */
    int s = (x > 0) - (x < 0);
    switch (s) {
    case -1:
        return "neg";
    case 0:
        return "zero";
    case 1:
        return "pos";
    default:
        return "?"; /* unreachable for int trichotomy */
    }
}

/* Demonstrate short-circuit: only call bump when left side is true. */
int short_circuit_and(int left, int *side_effect) {
    /* If left is 0, RHS must not run — that is the language rule, not a style choice. */
    return left && (++(*side_effect), 1);
}

int main(void) {
    int xs[] = {0, 1, 0, 2, -3};
    assert(count_truthy(xs, 5) == 3);
    assert(sign_name(-5)[0] == 'n');
    assert(sign_name(0)[0] == 'z');
    assert(sign_name(9)[0] == 'p');

    int se = 0;
    assert(short_circuit_and(0, &se) == 0);
    assert(se == 0);
    assert(short_circuit_and(1, &se) == 1);
    assert(se == 1);

    puts("00-02 OK");
    return 0;
}
