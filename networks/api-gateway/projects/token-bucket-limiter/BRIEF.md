# token-bucket-limiter

## Goal

Per-key token bucket with refill + deny metrics

## Acceptance

- [ ] Tests with `cargo test`
- [ ] Capacity + refill_per_sec math
- [ ] Per-client key isolation
- [ ] Deny counter / remaining tokens introspection
- [ ] Host-only (no distributed Redis required)

## Depends

Module 07.
