# 16 — Resilience: Circuit Breaker, Bulkhead, Timeout

If you cannot teach this module aloud without scrolling, you do not own it yet.

## Mental model

```
circuit breaker · bulkhead / bounded pool · call timeouts
fail-fast when open · isolate blast radius
```

## Do This

1. Open each `src/Lab16_*.java`. Read the **WHY** / **WORKED EXAMPLE** header.
2. Study the complete reference — predict each line before you run it.
3. Run from the java track root:

```bash
./scripts/run-lab.sh 16-01
./scripts/run-lab.sh 16-02
./scripts/run-lab.sh 16-03
```

4. Wipe method bodies (keep signatures + `main` tests). Reimplement blind until green.

## What You Should See

- Each lab prints `OK lab_XX_YY`.
- No exotic deps — only `javac` / `java` via the Makefile.

## Explanation (hardcore depth)

Circuit breakers stop calling a dying dependency after a failure threshold, then probe with half-open. Bulkheads bound concurrency so one slow dependency cannot starve the process. Timeouts convert hangs into controlled failures. Combine all three at every remote boundary.

## Common Mistakes

- Breaker that never half-opens (permanent outage).
- Shared unbounded pool across all dependencies.
- Timeout that does not interrupt / cancel work.

## Extra Credit / Hard Mode

1. Delete every method body in this module's labs. Re-implement **blind** after 48 hours.
2. Break one invariant on purpose; restore it with a failing-then-passing self-test.
3. Explain the module's production failure mode to a rubber duck.

## Checkpoint (answer aloud)

1. Closed vs open vs half-open?
2. Why a separate pool per dependency?
3. What does a timeout return vs throw?


## Diagram

```text
requests ──▶ bulkhead (isolates)
                 │
        ┌────────┼────────┐
        ▼        ▼        ▼
     pool A   pool B   reject
  circuit + timeout wrap each call
```

## Labs

- `16-01` — Circuit breaker
- `16-02` — Bulkhead / bounded pool
- `16-03` — Call timeout

```bash
./scripts/run-lab.sh 16-01
```

## Standards

**PRIMARY:** [JLS](https://docs.oracle.com/javase/specs/jls/se21/html/index.html) + [JVMS](https://docs.oracle.com/javase/specs/jvms/se21/html/index.html).
Track catalog: [REFERENCES.md](../REFERENCES.md).
