/*
 * Lab 11-01 — Event journal record
 *
 * WHY: Record/replay: append events to a journal.
 *
 * WORKED EXAMPLE: Push and read back.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdio.h>
#include <string.h>

typedef struct { int type; int value; } ev_t;
typedef struct { ev_t e[16]; int n; } journal_t;

int j_append(journal_t *j, int type, int value) {
    if (j->n >= 16) return -1;
    j->e[j->n].type = type;
    j->e[j->n].value = value;
    j->n++;
    return 0;
}

int main(void) {
    journal_t j;
    memset(&j, 0, sizeof j);
    assert(j_append(&j, 1, 10) == 0);
    assert(j_append(&j, 2, 20) == 0);
    assert(j.n == 2 && j.e[1].value == 20);
    puts("11-01 OK");
    return 0;
}
