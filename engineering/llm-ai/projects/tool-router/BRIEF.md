# tool-router

## Goal

Parse tool call → schema validate → allowlist → dispatch mock

## Acceptance

- [ ] Tests with `cargo test`
- [ ] Function name/args schema validation
- [ ] Fail-closed tool allowlist
- [ ] Mock dispatch returning tool message
- [ ] Defense only — no bypass recipes
- [ ] Host-testable sketches — fixtures/mocks only; no GPU training

## Depends

Modules 05, 02.
