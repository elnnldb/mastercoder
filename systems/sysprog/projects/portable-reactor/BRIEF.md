# portable-reactor

## Goal

Tiny library: add_fd / add_timer / run once; kqueue or poll.

## Layout

```
projects/portable-reactor/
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

io_uring backend.

## Depends

Modules 05, 06, 16.
