# mini-supervisor

## Goal

Supervise N children; restart on crash with backoff.

## Layout

```
projects/mini-supervisor/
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

Job control, cgroups.

## Depends

Modules 00, 01, 14.
