# 14 — Resilience

Hardcore floor: if you cannot teach these labs without scrolling, you do not own this topic yet.

## Mental model

Circuit breakers stop retry storms when a dependency is sick. Token buckets
shape outbound rate — burst up to capacity, then refill over time.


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

- `lab_14_01_circuit_breaker` — Closed / Open / HalfOpen
- `lab_14_02_token_bucket` — Rate limit with burst

## Do This

1. Read this lesson.
2. Run the reference labs green: `make lab 14` or per-file `zig test`
3. Study implementations + comments line by line.
4. Wipe function/method bodies (keep signatures + tests).
5. Reimplement blind until green; explain aloud.
6. 48h later: HARD MODE redo.

## Common Mistakes

- HalfOpen allowing unlimited probes.
- Token refill without capping at capacity.
- Coupling breaker state to wall-clock sleep in unit tests (use abstract ticks).

## Extra Credit / Hard Mode

Delete every lab body in this module. Rebuild from the test contracts only.

## Standards

**PRIMARY:** [Zig Language Reference](https://ziglang.org/documentation/master/) (pin to your toolchain version).
Track catalog: [REFERENCES.md](../REFERENCES.md).
