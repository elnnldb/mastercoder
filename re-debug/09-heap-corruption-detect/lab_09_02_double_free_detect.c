/*
 * Lab 09-02 — Double-free detect
 *
 * WHY: Track freed pointers in a quarantine set.
 *
 * WORKED EXAMPLE: Reject free of already-freed id.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdio.h>

typedef struct { int id; int freed; } slot_t;

int do_free(slot_t *s, int n, int id) {
    for (int i = 0; i < n; i++) {
        if (s[i].id == id) {
            if (s[i].freed) return -1; /* double free */
            s[i].freed = 1;
            return 0;
        }
    }
    return -2; /* unknown */
}

int main(void) {
    slot_t s[] = {{1,0},{2,0}};
    assert(do_free(s, 2, 1) == 0);
    assert(do_free(s, 2, 1) == -1);
    assert(do_free(s, 2, 3) == -2);
    puts("09-02 OK");
    return 0;
}
