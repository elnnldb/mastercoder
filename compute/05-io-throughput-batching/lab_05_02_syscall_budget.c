/*
 * Lab 05-02 — Syscall budget
 *
 * WHY: Stay under syscall budget by choosing batch size.
 *
 * WORKED EXAMPLE: ops=1000, batch=50 → 20 syscalls vs budget 30.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdio.h>

int syscalls_needed(int ops, int batch) {
    if (batch <= 0) return -1;
    return (ops + batch - 1) / batch;
}

int within_budget(int ops, int batch, int budget) {
    int n = syscalls_needed(ops, batch);
    return n >= 0 && n <= budget;
}

int main(void) {
    assert(syscalls_needed(1000, 50) == 20);
    assert(within_budget(1000, 50, 30));
    assert(!within_budget(1000, 10, 30));
    puts("05-02 OK");
    return 0;
}

