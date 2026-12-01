# plugin-pipeline

## Goal

Ordered filter chain with invariants

## Acceptance

- [ ] Tests with `cargo test`
- [ ] Named stages execute in order
- [ ] Invariants: authn before authz before upstream
- [ ] Rate-limit before upstream when present
- [ ] Reject invalid chains

## Depends

Module 15.
