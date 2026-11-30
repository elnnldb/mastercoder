/*
 * Lab 07-01 — Macro hygiene
 *
 * WHY: Unhygienic macros double-evaluate arguments and break if/else — production code reviews catch this.
 *
 * WORKED EXAMPLE: MAX, SWAP, ARRAY_COUNT behave correctly.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdio.h>

/* Parentheses protect precedence when embedded in larger expressions. */
#define MAX(a, b) ((a) > (b) ? (a) : (b))

/* do-while(0) makes a multi-statement macro a single statement for if/else. */
#define SWAP_INT(x, y)       \
    do {                     \
        int _swap_tmp = (x); \
        (x) = (y);           \
        (y) = _swap_tmp;     \
    } while (0)

#define ARRAY_COUNT(a) (sizeof(a) / sizeof((a)[0]))

/* Stringify for debugging labels. */
#define STR(x) #x

int bump_side(int *p) {
    return ++(*p);
}

int main(void) {
    assert(MAX(3, 5) == 5);
    assert(MAX(2 + 2, 3) == 4);

    /* Show double-eval hazard awareness: prefer inline fn for side effects.
     * We still test the hygienic SWAP and ARRAY_COUNT. */
    int a = 1, b = 2;
    SWAP_INT(a, b);
    assert(a == 2 && b == 1);

    int xs[] = {1, 2, 3, 4};
    assert(ARRAY_COUNT(xs) == 4);

    assert(STR(hello)[0] == 'h');

    int c = 0;
    (void)bump_side(&c);
    assert(c == 1);

    puts("07-01 OK");
    return 0;
}
