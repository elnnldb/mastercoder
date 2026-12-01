# 04 — Streams & FP

If you cannot teach this module aloud without scrolling, you do not own it yet.

## Mental model

```
lazy pipeline · intermediate vs terminal · collectors
Optional is a return type, not a field
```

## Do This

1. Open each `src/lab_04_*.java`. Read the **WHY** / **WORKED EXAMPLE** header.
2. Study the complete reference — predict each line before you run it.
3. Run from the java track root:

```bash
./scripts/run-lab.sh 04-01
./scripts/run-lab.sh 04-02
```

4. Wipe method bodies (keep signatures + `main` tests). Reimplement blind until green.

## What You Should See

- Each lab prints `OK lab_XX_YY`.
- No exotic deps — only `javac` / `java` via the Makefile.

## Explanation (hardcore depth)

Streams are lazy until a terminal op. Prefer clear collectors over mutable accumulation in `forEach`. `Optional` signals absence at API boundaries — never `.get()` without a proof; prefer `orElseThrow`, `map`, `flatMap`. Side effects in `map` are a smell; use `forEach`/`peek` sparingly. Parallel streams need associative ops and enough work to amortize fork-join overhead — default to sequential.

## Common Mistakes

- Calling get() on Optional without isPresent (use orElseThrow).
- Mutating shared state inside map.
- Parallelizing tiny pipelines.

## Extra Credit / Hard Mode

1. Delete every method body in this module's labs. Re-implement **blind** after 48 hours.
2. Break one invariant on purpose; restore it with a failing-then-passing self-test.
3. Explain the module's production failure mode to a rubber duck.

## Checkpoint (answer aloud)

1. Name three terminal operations.
2. Why is Optional not for fields?
3. When is parallelStream justified?


## Diagram

```text
source.stream()
  .filter · map · flatMap · reduce/collect
  lazy until terminal · parallel caution
```

## Labs

- `04-01` — Stream pipeline
- `04-02` — Optional at boundaries

```bash
./scripts/run-lab.sh 04-01
```

## Standards

**PRIMARY:** [JLS](https://docs.oracle.com/javase/specs/jls/se21/html/index.html) + [JVMS](https://docs.oracle.com/javase/specs/jvms/se21/html/index.html).
Track catalog: [REFERENCES.md](../REFERENCES.md).
