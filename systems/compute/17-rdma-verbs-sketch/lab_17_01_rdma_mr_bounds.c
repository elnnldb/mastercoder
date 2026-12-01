/*
 * Lab 17-01 — MR bounds check
 * WHY: Out-of-range RDMA access corrupts remote memory.
 * WORKED EXAMPLE: mr [1000,1000+64); offset 70 → reject.
 * HARD MODE: Wipe; add remote key mismatch.
 */
#include <assert.h>
#include <stdio.h>

typedef struct { unsigned long addr; unsigned long len; } mr_t;

static int mr_contains(mr_t m, unsigned long addr, unsigned long len) {
    if (len == 0) return 0;
    if (addr < m.addr) return 0;
    if (addr + len < addr) return 0; /* overflow */
    return addr + len <= m.addr + m.len;
}

int main(void) {
    mr_t m = {1000, 64};
    assert(mr_contains(m, 1000, 64));
    assert(!mr_contains(m, 1000, 65));
    assert(!mr_contains(m, 1070, 1));
    puts("17-01 OK");
    return 0;
}
