# 16 — Resilience (Circuit Breaker + Timeout)

If you cannot teach this module aloud without scrolling, you do not own it yet.

## Mental model

```
circuit breaker states · fail-fast when open
timeouts cancel work · never hang forever
```

## Do This

1. Open each `src/Lab16_*.kt`. Read the **WHY** / **WORKED EXAMPLE** header.
2. Study the complete reference — predict each line before you run it.
3. Run from the kotlin track root:

```bash
./scripts/run-lab.sh 16-01
./scripts/run-lab.sh 16-02
```

4. Wipe function bodies (keep signatures + `main` tests). Reimplement blind until green.

## What You Should See

- Each lab prints `OK lab_XX_YY`.
- Requires `kotlinc` / `kotlin` + kotlinx-coroutines (Makefile fetches jar).

## Explanation (hardcore depth)

Breakers stop calling a dying dependency after a threshold, then half-open to probe. Timeouts convert hangs into cancellations. Together they protect thread/coroutine pools from cascading failure.

## Common Mistakes

- Breaker that never recovers (stuck OPEN).
- Timeout that does not cancel the underlying job.
- Sharing one breaker across unrelated dependencies.

## Extra Credit / Hard Mode

1. Delete every function body in this module's labs. Re-implement **blind** after 48 hours.
2. Break one invariant on purpose; restore it with a failing-then-passing self-test.
3. Explain the module's production failure mode to a rubber duck.

## Checkpoint (answer aloud)

1. When does half-open become closed?
2. What exception does withTimeout throw?
3. Why per-dependency breakers?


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

- `16-01` — Circuit breaker
- `16-02` — Timeout + cancel

```bash
./scripts/run-lab.sh 16-01
```

## Standards

**PRIMARY:** [Kotlin language specification](https://kotlinlang.org/spec/introduction.html) + [KEEP](https://github.com/Kotlin/KEEP).
Track catalog: [REFERENCES.md](../REFERENCES.md).
