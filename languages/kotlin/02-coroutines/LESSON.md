# 02 — Coroutines

If you cannot teach this module aloud without scrolling, you do not own it yet.

## Mental model

```
suspend · structured concurrency · Dispatchers
Job cancel · withTimeout · never GlobalScope in prod
```

## Do This

1. Open each `src/Lab*.kt`. Read the **WHY** / **WORKED EXAMPLE** header.
2. Study the complete reference — predict each line before you run it.
3. Run from the kotlin track root:

```bash
./scripts/run-lab.sh 02-01
./scripts/run-lab.sh 02-02
```

4. Wipe function bodies (keep signatures + `main` tests). Reimplement blind until green.

## What You Should See

- Each lab prints `OK lab_XX_YY`.
- Requires `kotlinc` / `kotlin` on PATH (JDK 17+). No Gradle required for labs.

## Explanation (hardcore depth)

Coroutines are **structured**: children fail/cancel with parents. Prefer `coroutineScope` / `supervisorScope` over `GlobalScope`. `withTimeout` cancels on deadline. Switch dispatchers for blocking IO (`Dispatchers.IO`). Cancellation is cooperative — check `isActive` / use cancellable suspending APIs. Unbounded fan-out is a production incident.

## Common Mistakes

- GlobalScope.launch for request work.
- Ignoring CancellationException.
- Blocking on Dispatchers.Main/Default.

## Extra Credit / Hard Mode

1. Delete every function body in this module's labs. Re-implement **blind** after 48 hours.
2. Break one invariant on purpose; restore it with a failing-then-passing self-test.
3. Explain the module's production failure mode to a rubber duck.

## Checkpoint (answer aloud)

1. What is structured concurrency?
2. withTimeout vs delay forever?
3. When Dispatchers.IO?


## Diagram

```text
CoroutineScope ──▶ launch/async
       │
  Job cancel ──▶ cooperative cancellation
  Dispatchers · structured concurrency
```

## Labs

- `02-01` — Structured async sum
- `02-02` — Timeout & cancel model

```bash
./scripts/run-lab.sh 02-01
```

## Standards

**PRIMARY:** [Kotlin language specification](https://kotlinlang.org/spec/introduction.html) + [KEEP](https://github.com/Kotlin/KEEP).
Track catalog: [REFERENCES.md](../REFERENCES.md).
