# 15 — Resilience (Circuit Breaker + Rate Limit)

Retry alone is not enough. Hardcore services **trip open** on failure storms and
**rate-limit** outbound calls so one dependency cannot melt you.

## Mental model

```
Circuit: closed → (failures) → open → (cooldown) → half-open → closed|open
Rate limit: allow N per window (or token bucket); reject excess
```


## Diagram

```text
call downstream
       │
       ├─ success ──▶ ok
       ├─ timeout ──▶ fail fast
       ├─ errors  ──▶ circuit: closed→open→half-open
       └─ overload──▶ bulkhead / rate limit
```

## Labs

- `Lab1501CircuitBreaker` — Closed / open / half-open
- `Lab1502RateLimit` — Fixed-window rate limiter

## Do This

1. Read this lesson.
2. `make lab 15` or `swift test --filter 15`
3. Wipe bodies; rebuild from tests.

## Checkpoint

1. What happens to callers while the circuit is open?
2. Why rate-limit *outbound* vendor calls?

## Standards

**PRIMARY:** [The Swift Programming Language](https://docs.swift.org/swift-book/documentation/the-swift-programming-language/) + [Swift Evolution](https://github.com/apple/swift-evolution).
Track catalog: [REFERENCES.md](../REFERENCES.md).
