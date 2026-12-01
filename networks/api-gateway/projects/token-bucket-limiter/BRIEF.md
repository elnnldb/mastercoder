# token-bucket-limiter

## Goal

Per-key token bucket with refill + deny metrics

## Run

```bash
cd projects/token-bucket-limiter
cargo test
```

Host-only (no distributed Redis required).

## Acceptance

- [x] Tests with `cargo test`
- [x] Capacity + refill_per_sec math
- [x] Per-client key isolation
- [x] Deny counter / remaining tokens introspection
- [x] Host-only (no distributed Redis required)

## Depends

Module 07.
