# 06 — Memory & GC

If you cannot teach this module aloud without scrolling, you do not own it yet.

## Mental model

```
stack vs heap · escape analysis · GC roots
Soft/Weak/Phantom · allocation churn kills throughput
```

## Do This

1. Open each `src/lab_06_*.java`. Read the **WHY** / **WORKED EXAMPLE** header.
2. Study the complete reference — predict each line before you run it.
3. Run from the java track root:

```bash
./scripts/run-lab.sh 06-01
./scripts/run-lab.sh 06-02
```

4. Wipe method bodies (keep signatures + `main` tests). Reimplement blind until green.

## What You Should See

- Each lab prints `OK lab_XX_YY`.
- No exotic deps — only `javac` / `java` via the Makefile.

## Explanation (hardcore depth)

Objects live on the heap until unreachable from GC roots. Escape analysis may scalar-replace non-escaping objects. Allocation churn (per-request large arrays, string concat in hot loops) drives GC pressure. Soft refs for caches, weak for canonical maps, phantom for post-mortem cleanup — each has different clearing semantics. Measure with flight recorder / GC logs before guessing collectors.

## Common Mistakes

- Caching everything with SoftReference without size bounds.
- Listening for OutOfMemoryError as normal control flow.
- Building strings with + in tight loops.

## Extra Credit / Hard Mode

1. Delete every method body in this module's labs. Re-implement **blind** after 48 hours.
2. Break one invariant on purpose; restore it with a failing-then-passing self-test.
3. Explain the module's production failure mode to a rubber duck.

## Checkpoint (answer aloud)

1. Name three GC roots.
2. Weak vs Soft reference clearing?
3. Why does StringBuilder beat + in a loop?


## Diagram

```text
new Object ──▶ young gen ──▶ survivor ──▶ old
  GC pause · roots · escape analysis
  prefer fewer allocations in hot paths
```

## Labs

- `06-01` — Weak canonical cache
- `06-02` — Avoid allocation churn

```bash
./scripts/run-lab.sh 06-01
```

## Standards

**PRIMARY:** [JLS](https://docs.oracle.com/javase/specs/jls/se21/html/index.html) + [JVMS](https://docs.oracle.com/javase/specs/jvms/se21/html/index.html).
Track catalog: [REFERENCES.md](../REFERENCES.md).
