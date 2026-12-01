# arena-allocator

## Goal

Bump / arena allocator: allocate from a region, reset in O(1), no per-object free.

## Layout

```
projects/arena-allocator/
  Makefile
  include/arena.h
  src/arena.c
  tests/test_arena.c
```

## Acceptance

- [ ] `arena_init` / `arena_alloc` / `arena_reset` / `arena_destroy`
- [ ] Alignment support (e.g. 8 or 16)
- [ ] OOM path returns NULL (or error code) without UB
- [ ] Tests: many small allocs, reset reclaims, alignment holds

## Non-goals

Thread-safe arena, individual free.

## Depends

Modules 01, 05, 09.
