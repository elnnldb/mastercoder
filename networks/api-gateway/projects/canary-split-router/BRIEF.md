# canary-split-router

## Goal

Percent weight stable/canary upstream pick

## Acceptance

- [ ] Tests with `cargo test`
- [ ] `canary_percent` 0..=100 validation
- [ ] Deterministic roll → Stable/Canary lane
- [ ] Map lane → upstream cluster id
- [ ] Host-only (no service mesh required)

## Depends

Module 17.
