# 18 — Resilience Patterns (expert floor)

Retries alone are not resilience. A **circuit breaker** sheds load when a
dependency is sick; a **token bucket** shapes outbound rate so you do not become
the thundering herd.

## Mental model

```
breaker: Closed → (failures) → Open → (cooldown) → HalfOpen → Closed|Open
bucket: tokens += rate * Δt; allow iff tokens >= cost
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

- `18-01` — Circuit breaker
- `18-02` — Token bucket rate limit

```bash
make lab LAB=18-01
```

## Checkpoint

1. What does HalfOpen protect against vs staying Open forever?
2. Why refill proportional to elapsed time instead of a fixed tick?
3. Where do breaker + bucket sit relative to retry budgets (module 13)?

## Standards

**PRIMARY:** ISO/IEC 14882 (C++20) + [C++ Core Guidelines](https://isocpp.github.io/CppCoreGuidelines/CppCoreGuidelines).
Track catalog: [REFERENCES.md](../REFERENCES.md).
