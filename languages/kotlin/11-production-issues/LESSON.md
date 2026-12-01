# 11 — Production Issues

If you cannot teach this module aloud without scrolling, you do not own it yet.

## Mental model

```
timeouts · retry budget · supervisor · partial failure
cancellation · idempotency
```

## Do This

1. Open each `src/Lab*.kt`. Read the **WHY** / **WORKED EXAMPLE** header.
2. Study the complete reference — predict each line before you run it.
3. Run from the kotlin track root:

```bash
./scripts/run-lab.sh 11-01
./scripts/run-lab.sh 11-02
```

4. Wipe function bodies (keep signatures + `main` tests). Reimplement blind until green.

## What You Should See

- Each lab prints `OK lab_XX_YY`.
- Requires `kotlinc` / `kotlin` on PATH (JDK 17+). No Gradle required for labs.

## Explanation (hardcore depth)

Bound work. Retry with budget. Settle batches so one failure does not erase siblings. Use supervisorScope when sibling failures should not cancel peers. Propagate cancel.

## Common Mistakes

- Infinite retry.
- One shared unbounded scope for all IO.
- Swallowing cancellation.

## Extra Credit / Hard Mode

1. Delete every function body in this module's labs. Re-implement **blind** after 48 hours.
2. Break one invariant on purpose; restore it with a failing-then-passing self-test.
3. Explain the module's production failure mode to a rubber duck.

## Checkpoint (answer aloud)

1. Why retry budget?
2. supervisorScope vs coroutineScope?
3. How to settle a batch?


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

- `11-01` — Retry budget
- `11-02` — Settle batch

```bash
./scripts/run-lab.sh 11-01
```

## Standards

**PRIMARY:** [Kotlin language specification](https://kotlinlang.org/spec/introduction.html) + [KEEP](https://github.com/Kotlin/KEEP).
Track catalog: [REFERENCES.md](../REFERENCES.md).
