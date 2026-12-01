# threat-model-gate

## Goal

STRIDE checklist + trust-boundary DFD gate for a small API

## Acceptance

- [ ] Tests with `cargo test`
- [ ] Defensive only — no exploit code
- [ ] Fail closed on HIGH where applicable
- [ ] Secrets never logged (use teaching fixtures only)

## Depends

Modules 00, 02, 03.
