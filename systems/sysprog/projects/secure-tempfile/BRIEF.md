# secure-tempfile

## Goal

Create temp under jail dir; O_CLOEXEC; wipe secrets.

## Layout

```
projects/secure-tempfile/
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

Full LSM policy.

## Depends

Modules 15, 08.
