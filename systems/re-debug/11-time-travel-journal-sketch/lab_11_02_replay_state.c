/*
 * Lab 11-02 — Replay journal to state
 *
 * WHY: Rebuild state by replaying recorded events.
 *
 * WORKED EXAMPLE: Apply set/add ops.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdio.h>

typedef struct { int type; int value; } ev_t; /* 1=set 2=add */

int replay(const ev_t *e, int n) {
    int x = 0;
    for (int i = 0; i < n; i++) {
        if (e[i].type == 1) x = e[i].value;
        else if (e[i].type == 2) x += e[i].value;
    }
    return x;
}

int main(void) {
    ev_t log[] = {{1, 5}, {2, 3}, {2, -1}};
    assert(replay(log, 3) == 7);
    puts("11-02 OK");
    return 0;
}
