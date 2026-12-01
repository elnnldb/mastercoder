/*
 * Lab 03-01 — Arena bump allocator
 *
 * WHY: Bump alloc is O(1) and locality-friendly for ephemeral objects.
 *
 * WORKED EXAMPLE: alloc 8 then 8; reset frees all.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>

typedef struct {
    uint8_t *base;
    size_t cap;
    size_t off;
} Arena;

void *arena_alloc(Arena *a, size_t n) {
    if (a->off + n > a->cap) return NULL;
    void *p = a->base + a->off;
    a->off += n;
    return p;
}

void arena_reset(Arena *a) { a->off = 0; }

int main(void) {
    uint8_t buf[64];
    Arena a = {buf, sizeof buf, 0};
    void *p1 = arena_alloc(&a, 8);
    void *p2 = arena_alloc(&a, 8);
    assert(p1 && p2);
    assert((uint8_t *)p2 == (uint8_t *)p1 + 8);
    assert(arena_alloc(&a, 100) == NULL);
    arena_reset(&a);
    assert(a.off == 0);
    assert(arena_alloc(&a, 64));
    puts("03-01 OK");
    return 0;
}

