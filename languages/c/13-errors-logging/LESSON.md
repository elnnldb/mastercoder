# 13 — Errors & Logging

Prefer explicit error codes (or Result structs) over errno-only. Logs are for
operators — structured fields beat free-form strings.


## Diagram

```text
Error → classify → handle or propagate
  ┌────────┐   ┌──────────┐   ┌───────┐
  │ domain │ → │ log+ctx  │ → │ sink  │
  └────────┘   └──────────┘   └───────┘
  structured fields · correlation id · levels
```

## Labs

- `13-01` — Error codes & context
- `13-02` — Structured logging

## Checkpoint

1. When do you map domain errors vs propagate them?
2. Why avoid logging secrets / PII?
3. Why is `assert` not an error-handling strategy for expected failures?

## Production depth

Ship this module only when invariants are explicit, failure modes are named, and tests reject hostile/partial input. Prefer fail-closed behavior, bounded buffers, and measurable gates (asserts, goldens, caps) over “works on happy path.”

## Standards

**PRIMARY:** ISO/IEC 9899 (C11/C17) + [POSIX.1-2017](https://pubs.opengroup.org/onlinepubs/9699919799/) for systems APIs.
Track catalog: [REFERENCES.md](../REFERENCES.md).
