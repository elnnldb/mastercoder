# multi-sink-router

## Goal

Level/service rules with mandatory default sink

## Run

```bash
cd projects/multi-sink-router
cargo test
```

Host-testable sketches — no SIEM vendor lock-in; redact secrets before emit.

## Acceptance

- [ ] Tests with `cargo test`
- [ ] Host-testable sketches / fixtures only
- [ ] Fail-closed / no silent drop where claimed
- [ ] Ethics: never log secrets; defense-only redaction

## Depends

Modules 10.
