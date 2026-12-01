/*
 * Lab 03-02 — Arena scoped reset
 *
 * WHY: Mark/reset scopes nested lifetimes without free lists.
 *
 * WORKED EXAMPLE: mark at 8; alloc more; reset to mark restores offset.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdint.h>
#include <stdio.h>

typedef struct {
    uint8_t *base;
    size_t cap;
    size_t off;
} Arena;

typedef size_t ArenaMark;

void *arena_alloc(Arena *a, size_t n) {
    if (a->off + n > a->cap) return NULL;
    void *p = a->base + a->off;
    a->off += n;
    return p;
}

ArenaMark arena_mark(const Arena *a) { return a->off; }

void arena_reset_to(Arena *a, ArenaMark m) {
    if (m <= a->off) a->off = m;
}

int main(void) {
    uint8_t buf[32];
    Arena a = {buf, sizeof buf, 0};
    assert(arena_alloc(&a, 8));
    ArenaMark m = arena_mark(&a);
    assert(arena_alloc(&a, 8));
    assert(a.off == 16);
    arena_reset_to(&a, m);
    assert(a.off == 8);
    puts("03-02 OK");
    return 0;
}

