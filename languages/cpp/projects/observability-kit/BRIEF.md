# observability-kit

## Goal

Error context + structured fields with secret redaction.

## Layout

```
projects/observability-kit/
  include/obs/...
  tests/obs_test.cpp
```

## Acceptance

- [ ] Attach key/value context to errors / results
- [ ] Redact keys matching secret patterns (password, token, …)
- [ ] Compose with retry / settle from production labs mentally
- [ ] Tests prove redaction and context propagation

## Non-goals

Full OpenTelemetry exporter.

## Depends

Modules 06, 13, 15.
