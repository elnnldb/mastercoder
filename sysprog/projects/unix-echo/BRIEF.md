# unix-echo

## Goal

AF_UNIX echo with backlog + graceful SIGTERM.

## Layout

```
projects/unix-echo/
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

TCP, TLS.

## Depends

Modules 03, 06, 14.
