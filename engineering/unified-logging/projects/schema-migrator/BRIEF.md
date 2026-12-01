# schema-migrator

## Goal

v1→v2 field migrate; reject unknown schema versions

## Run

```bash
cd projects/schema-migrator
cargo test
```

Host-testable sketches — no SIEM vendor lock-in; redact secrets before emit.

## Acceptance

- [ ] Tests with `cargo test`
- [ ] Host-testable sketches / fixtures only
- [ ] Fail-closed / no silent drop where claimed
- [ ] Ethics: never log secrets; defense-only redaction

## Depends

Modules 13.
