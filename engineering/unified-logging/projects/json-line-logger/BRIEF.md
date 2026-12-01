# json-line-logger

## Goal

Ordered JSON-line encoder with required-field fail-closed gate

## Run

```bash
cd projects/json-line-logger
cargo test
```

Host-testable sketches — no SIEM vendor lock-in; redact secrets before emit.

## Acceptance

- [ ] Tests with `cargo test`
- [ ] Host-testable sketches / fixtures only
- [ ] Fail-closed / no silent drop where claimed
- [ ] Ethics: never log secrets; defense-only redaction

## Depends

Modules 03, 01.
