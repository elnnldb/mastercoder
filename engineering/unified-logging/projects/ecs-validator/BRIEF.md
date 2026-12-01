# ecs-validator

## Goal

ECS-like field catalog + strict unknown-field reject

## Run

```bash
cd projects/ecs-validator
cargo test
```

Host-testable sketches — no SIEM vendor lock-in; redact secrets before emit.

## Acceptance

- [ ] Tests with `cargo test`
- [ ] Host-testable sketches / fixtures only
- [ ] Fail-closed / no silent drop where claimed
- [ ] Ethics: never log secrets; defense-only redaction

## Depends

Modules 04.
