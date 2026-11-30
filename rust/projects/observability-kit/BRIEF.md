# observability-kit

## Goal

Reusable tracing + error-mapping helpers for apps and libraries.

## Layout

```
projects/observability-kit/
  Cargo.toml
  src/lib.rs
  src/error.rs
  src/layer.rs
  tests/log.rs
```

## Acceptance

- [ ] Install a tracing subscriber (fmt or JSON) behind a small API
- [ ] Map domain errors → structured fields (`code`, `message`)
- [ ] Redact helper for secrets in span fields
- [ ] Tests assert fields present (use `tracing-test` or a custom layer)

## Non-goals

Full OpenTelemetry exporter pipeline.

## Depends

Modules 06, 15, 17 (redaction).
