# 05 — Concurrency

If you cannot teach this module aloud without scrolling, you do not own it yet.

## Mental model

```
happens-before · volatile visibility · locks · ExecutorService
race ≠ data race; always bound thread pools
```

## Do This

1. Open each `src/lab_05_*.java`. Read the **WHY** / **WORKED EXAMPLE** header.
2. Study the complete reference — predict each line before you run it.
3. Run from the java track root:

```bash
./scripts/run-lab.sh 05-01
./scripts/run-lab.sh 05-02
```

4. Wipe method bodies (keep signatures + `main` tests). Reimplement blind until green.

## What You Should See

- Each lab prints `OK lab_XX_YY`.
- No exotic deps — only `javac` / `java` via the Makefile.

## Explanation (hardcore depth)

Threads share heap; without synchronization you get stale reads and lost updates. `volatile` gives visibility, not atomic compound actions. Prefer `java.util.concurrent` atomics, locks, and executors over hand-rolled wait/notify. **Unbounded** `newCachedThreadPool` / unbounded queues are production incidents under load. Always name threads, set limits, and shut down pools. Interruptions are cooperative — propagate or restore the interrupt flag.

## Common Mistakes

- Cached thread pool for request fan-out.
- Synchronizing on public mutable objects.
- Swallowing InterruptedException.

## Extra Credit / Hard Mode

1. Delete every method body in this module's labs. Re-implement **blind** after 48 hours.
2. Break one invariant on purpose; restore it with a failing-then-passing self-test.
3. Explain the module's production failure mode to a rubber duck.

## Checkpoint (answer aloud)

1. What does volatile guarantee and not guarantee?
2. Why bound thread pools?
3. How do you restore an interrupt?


## Diagram

```text
Thread/Task A ──┐
Thread/Task B ──┼──▶ shared state?
Thread/Task C ──┘         │
                    mutex / channel / atomic
  prefer message passing over shared mut
```

## Labs

- `05-01` — Atomic counter
- `05-02` — Bounded executor

```bash
./scripts/run-lab.sh 05-01
```

## Standards

**PRIMARY:** [JLS](https://docs.oracle.com/javase/specs/jls/se21/html/index.html) + [JVMS](https://docs.oracle.com/javase/specs/jvms/se21/html/index.html).
Track catalog: [REFERENCES.md](../REFERENCES.md).
