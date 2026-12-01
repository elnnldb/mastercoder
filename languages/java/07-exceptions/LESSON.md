# 07 — Exceptions

If you cannot teach this module aloud without scrolling, you do not own it yet.

## Mental model

```
checked vs unchecked · try-with-resources · suppressed
exceptions for expected failure at boundaries; bugs → assert/illegal state
```

## Do This

1. Open each `src/lab_07_*.java`. Read the **WHY** / **WORKED EXAMPLE** header.
2. Study the complete reference — predict each line before you run it.
3. Run from the java track root:

```bash
./scripts/run-lab.sh 07-01
./scripts/run-lab.sh 07-02
```

4. Wipe method bodies (keep signatures + `main` tests). Reimplement blind until green.

## What You Should See

- Each lab prints `OK lab_XX_YY`.
- No exotic deps — only `javac` / `java` via the Makefile.

## Explanation (hardcore depth)

Checked exceptions force callers to decide; overuse creates ceremony. Unchecked for programming errors (`IllegalArgumentException`, `IllegalStateException`). try-with-resources guarantees close order and attaches **suppressed** exceptions. Never catch Exception/Throwable to log-and-ignore. Translate low-level failures at boundaries into domain types; preserve cause chains.

## Common Mistakes

- catch (Exception e) { /* ignore */ }
- Returning null instead of throwing/Result at parse boundaries.
- Closing streams manually without finally/TWR.

## Extra Credit / Hard Mode

1. Delete every method body in this module's labs. Re-implement **blind** after 48 hours.
2. Break one invariant on purpose; restore it with a failing-then-passing self-test.
3. Explain the module's production failure mode to a rubber duck.

## Checkpoint (answer aloud)

1. What are suppressed exceptions?
2. When is a checked exception justified?
3. Why preserve cause chains?


## Diagram

```text
throwable
  ├─ Error (JVM)
  └─ Exception
       ├─ checked (must declare/handle)
       └─ RuntimeException (unchecked)
  try-with-resources · cause chains
```

## Labs

- `07-01` — try-with-resources & suppressed
- `07-02` — Cause chains & mapping

```bash
./scripts/run-lab.sh 07-01
```

## Standards

**PRIMARY:** [JLS](https://docs.oracle.com/javase/specs/jls/se21/html/index.html) + [JVMS](https://docs.oracle.com/javase/specs/jvms/se21/html/index.html).
Track catalog: [REFERENCES.md](../REFERENCES.md).
