/*
 * Lab 14-02 — bounded backlog / FD budget
 *
 * WHY: EMFILE/ENFILE take down naïve servers. Track an FD budget and refuse
 * new accepts when exhausted — backpressure beats crashing.
 *
 * WORKED EXAMPLE: budget 3; fourth acquire fails; release frees a slot.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdio.h>

typedef struct {
    int limit;
    int used;
} fd_budget_t;

void fd_budget_init(fd_budget_t *b, int limit) {
    b->limit = limit;
    b->used = 0;
}

int fd_budget_acquire(fd_budget_t *b) {
    if (b->used >= b->limit) return -1;
    b->used++;
    return 0;
}

void fd_budget_release(fd_budget_t *b) {
    if (b->used > 0) b->used--;
}

int fd_budget_available(const fd_budget_t *b) {
    return b->limit - b->used;
}

int main(void) {
    fd_budget_t b;
    fd_budget_init(&b, 3);
    assert(fd_budget_acquire(&b) == 0);
    assert(fd_budget_acquire(&b) == 0);
    assert(fd_budget_acquire(&b) == 0);
    assert(fd_budget_acquire(&b) == -1);
    assert(fd_budget_available(&b) == 0);
    fd_budget_release(&b);
    assert(fd_budget_available(&b) == 1);
    assert(fd_budget_acquire(&b) == 0);
    puts("14-02 OK");
    return 0;
}
