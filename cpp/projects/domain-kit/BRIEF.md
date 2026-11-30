# domain-kit

## Goal

Small domain library with SOLID ports and a pure core (no I/O in core types).

## Layout

```
projects/domain-kit/
  include/domain/...
  src/...
  tests/domain_test.cpp
```

## Acceptance

- [ ] Abstract ports for persistence / clock / notifier
- [ ] Pure domain functions unit-tested without fakes for filesystem
- [ ] One adapter implementation for tests (in-memory)
- [ ] No god class; ISP-sized interfaces

## Non-goals

HTTP server, ORM.

## Depends

Modules 09, 11.
