# cache-sidecar

## Goal

LRU+TTL cache with write-through and invalidate

## Layout

```
projects/cache-sidecar/
  README.md   # your notes
  src/        # your code
  tests/      # pytest
```

## Acceptance

- [ ] Uses in-process fakes only (no cloud deps)
- [ ] Tests green under `pytest`
- [ ] You can teach the failure modes

## Non-goals

Production vendor SDKs, real plant connectivity, offensive ICS tooling.

## Depends

Modules 05, 06.
