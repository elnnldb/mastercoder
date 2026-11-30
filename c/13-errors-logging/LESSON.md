# 13 — Errors & Logging

Prefer explicit error codes (or Result structs) over errno-only. Logs are for
operators — structured fields beat free-form strings.

## Labs

- `13-01` — Error codes & context
- `13-02` — Structured logging

## Checkpoint

1. When do you map domain errors vs propagate them?
2. Why avoid logging secrets / PII?
3. Why is `assert` not an error-handling strategy for expected failures?
