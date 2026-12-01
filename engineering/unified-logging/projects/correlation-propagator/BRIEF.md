# correlation-propagator

## Goal

Extract/inject W3C-like traceparent and stamp log fields

## Run

```bash
cd projects/correlation-propagator
cargo test
```

Host-testable sketches — no SIEM vendor lock-in; redact secrets before emit.

## Acceptance

- [ ] Tests with `cargo test`
- [ ] Host-testable sketches / fixtures only
- [ ] Fail-closed / no silent drop where claimed
- [ ] Ethics: never log secrets; defense-only redaction

## Depends

Modules 06, 07.
