# 14 — Production Issues

Batch jobs fail partially. Remotes flake. Retries without budgets amplify outages.


## Diagram

```text
Symptom → measure → hypothesize → fix → verify
  ┌─────────┐   ┌──────┐   ┌───────┐
  │ latency │   │ CPU  │   │ leaks │
  │ errors  │──▶│ heap │──▶│ races │
  └─────────┘   └──────┘   └───────┘
  Reproduce locally · add guardrails · ship
```

## Labs

- `14-01` — Partial failure batch
- `14-02` — Retry + backoff budget

## Checkpoint

1. When should a batch return multi-status vs fail-fast?
2. Why add jitter to backoff?
3. What is a retry budget?

## Production depth

Ship this module only when invariants are explicit, failure modes are named, and tests reject hostile/partial input. Prefer fail-closed behavior, bounded buffers, and measurable gates (asserts, goldens, caps) over “works on happy path.”

## Standards

**PRIMARY:** ISO/IEC 9899 (C11/C17) + [POSIX.1-2017](https://pubs.opengroup.org/onlinepubs/9699919799/) for systems APIs.
Track catalog: [REFERENCES.md](../REFERENCES.md).
