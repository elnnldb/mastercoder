# 15 — Production Issues

Expert code fails **loudly, locally, and observably** — and degrades under load.

## Failure modes

| Mode | Symptom | Lab |
|------|---------|-----|
| No cancellation | leaked threads / tasks | 15-01 |
| All-or-nothing batch | one bad item fails job | 15-02 |
| Hot retry | thundering herd | 15-03 |
| Alloc on hot path | latency spikes | 15-04 |

## Rules

- Propagate cancel flags; join with a timeout mindset in tests.
- Settle batches with per-item errors.
- Retry with **budget + backoff schedule** (inject sleep for tests).
- Measure before micro-optimizing; then kill needless clone/alloc.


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

- `15-01` — Cancellation without hangs
- `15-02` — Partial failure settle
- `15-03` — Retry + backoff delays
- `15-04` — Hot path (no alloc)

## Checkpoint

1. Is cancel an error or a control-flow signal?
2. What is your retry budget for a vendor API?

## Standards

**PRIMARY:** [The Rust Reference](https://doc.rust-lang.org/reference/).
Track catalog: [REFERENCES.md](../REFERENCES.md).
