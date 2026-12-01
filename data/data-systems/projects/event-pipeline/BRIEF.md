# event-pipeline

## Goal

Bounded queue + at-least-once worker + DLQ

## Layout

```
projects/event-pipeline/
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

Modules 02, 04, 16.
