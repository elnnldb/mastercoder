# shm-ring

## Goal

SPSC ring over MAP_ANON shared between parent/child.

## Layout

```
projects/shm-ring/
  Makefile
  src/
  include/
  tests/
```

## Acceptance

- [ ] Clear public header
- [ ] At least one automated test
- [ ] Document macOS + Linux behavior differences if any

## Non-goals

MPMC, futex.

## Depends

Modules 04, 07, 11.
