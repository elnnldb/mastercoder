# 13 — Production Issues (expert floor)

Batch settle and bounded retry — unbounded optimism is an incident.

## Mental model

```
settle: per-item Ok|Err → counts + details
retry: attempts_used < max; succeed or exhaust
```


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

- `13-01` — Batch settle / partial failure
- `13-02` — Retry + budget

```bash
make lab LAB=13-01
```

## Checkpoint

1. Why must a batch report both successes and failures?
2. What production failure does unbounded retry cause?
3. Where would you add jitter in a real client?

## Standards

**PRIMARY:** ISO/IEC 14882 (C++20) + [C++ Core Guidelines](https://isocpp.github.io/CppCoreGuidelines/CppCoreGuidelines).
Track catalog: [REFERENCES.md](../REFERENCES.md).
