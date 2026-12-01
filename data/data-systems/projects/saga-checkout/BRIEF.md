# saga-checkout

## Goal

Multi-step saga with compensations and idempotency keys

## Layout

```
projects/saga-checkout/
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

Modules 02, 13.
