/*
 * Lab 18-02 — eBPF-like verdict table
 * WHY: Programs return allow/drop; unknown codes fail closed.
 * WORKED EXAMPLE: 1=pass 0=drop; other → drop.
 * HARD MODE: Wipe; add redirect code.
 */
#include <assert.h>
#include <stdio.h>

static int verdict_pass(int code) {
    return code == 1;
}

int main(void) {
    assert(verdict_pass(1));
    assert(!verdict_pass(0));
    assert(!verdict_pass(99));
    puts("18-02 OK");
    return 0;
}
