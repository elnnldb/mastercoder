# 12 — Production Issues

If you cannot teach this module aloud without scrolling, you do not own it yet.

## Mental model

```
timeouts · retries with jitter · partial failure · bulkheads
cancel / interrupt · idempotency keys
```

## Do This

1. Open each `src/lab_12_*.java`. Read the **WHY** / **WORKED EXAMPLE** header.
2. Study the complete reference — predict each line before you run it.
3. Run from the java track root:

```bash
./scripts/run-lab.sh 12-01
./scripts/run-lab.sh 12-02
```

4. Wipe method bodies (keep signatures + `main` tests). Reimplement blind until green.

## What You Should See

- Each lab prints `OK lab_XX_YY`.
- No exotic deps — only `javac` / `java` via the Makefile.

## Explanation (hardcore depth)

Production fails partially. Bound every remote call with timeouts. Retries need budget + jitter or you amplify outages. Isolate thread pools (bulkheads). Make side-effecting operations idempotent. Propagate cancellation. Log structured fields, not string soup. Prefer settle/allSettled patterns for batch jobs so one failure does not erase siblings' results.

## Common Mistakes

- Retry without backoff on 500 storms.
- One giant executor for all I/O.
- Ignoring interrupt when shutting down.

## Extra Credit / Hard Mode

1. Delete every method body in this module's labs. Re-implement **blind** after 48 hours.
2. Break one invariant on purpose; restore it with a failing-then-passing self-test.
3. Explain the module's production failure mode to a rubber duck.

## Checkpoint (answer aloud)

1. Why jitter on retries?
2. What is a bulkhead?
3. How do you settle a batch with mixed success?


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

- `12-01` — Retry with budget
- `12-02` — Partial failure settle

```bash
./scripts/run-lab.sh 12-01
```

## Standards

**PRIMARY:** [JLS](https://docs.oracle.com/javase/specs/jls/se21/html/index.html) + [JVMS](https://docs.oracle.com/javase/specs/jvms/se21/html/index.html).
Track catalog: [REFERENCES.md](../REFERENCES.md).
