# 02 — Generics & PECS

If you cannot teach this module aloud without scrolling, you do not own it yet.

## Mental model

```
T erased at runtime · PECS: producer Extends, consumer Super
bounded wildcards · capture helpers
```

## Do This

1. Open each `src/lab_02_*.java`. Read the **WHY** / **WORKED EXAMPLE** header.
2. Study the complete reference — predict each line before you run it.
3. Run from the java track root:

```bash
./scripts/run-lab.sh 02-01
./scripts/run-lab.sh 02-02
```

4. Wipe method bodies (keep signatures + `main` tests). Reimplement blind until green.

## What You Should See

- Each lab prints `OK lab_XX_YY`.
- No exotic deps — only `javac` / `java` via the Makefile.

## Explanation (hardcore depth)

`List<String>` is not a subtype of `List<Object>` — that would break soundness. **PECS**: use `? extends T` when you only produce/read T, `? super T` when you only consume/write T. Type erasure means you cannot `new T()` or check `instanceof List<String>` reliably. Capture helpers (private generic methods) unlock wildcard APIs. Prefer bounded type params on methods over raw types — raw types disable checking.

## Common Mistakes

- Using raw List and suppressing warnings.
- Declaring List<Object> when you need List<?> or List<? extends T>.
- Trying to new T() without a factory/Class token.

## Extra Credit / Hard Mode

1. Delete every method body in this module's labs. Re-implement **blind** after 48 hours.
2. Break one invariant on purpose; restore it with a failing-then-passing self-test.
3. Explain the module's production failure mode to a rubber duck.

## Checkpoint (answer aloud)

1. Why is List<String> not a List<Object>?
2. State PECS in one sentence.
3. What does erasure erase?


## Diagram

```text
List<? extends T>  // producer → get T
List<? super T>    // consumer → add T
  PECS · erasure at runtime · bridges
```

## Labs

- `02-01` — PECS copy
- `02-02` — Bounded type params

```bash
./scripts/run-lab.sh 02-01
```

## Standards

**PRIMARY:** [JLS](https://docs.oracle.com/javase/specs/jls/se21/html/index.html) + [JVMS](https://docs.oracle.com/javase/specs/jvms/se21/html/index.html).
Track catalog: [REFERENCES.md](../REFERENCES.md).
