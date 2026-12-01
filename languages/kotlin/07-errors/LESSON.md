# 07 — Errors & Result

If you cannot teach this module aloud without scrolling, you do not own it yet.

## Mental model

```
Throwable hierarchy · Result · runCatching
cause chains · boundary mapping
```

## Do This

1. Open each `src/Lab*.kt`. Read the **WHY** / **WORKED EXAMPLE** header.
2. Study the complete reference — predict each line before you run it.
3. Run from the kotlin track root:

```bash
./scripts/run-lab.sh 07-01
./scripts/run-lab.sh 07-02
```

4. Wipe function bodies (keep signatures + `main` tests). Reimplement blind until green.

## What You Should See

- Each lab prints `OK lab_XX_YY`.
- Requires `kotlinc` / `kotlin` on PATH (JDK 17+). No Gradle required for labs.

## Explanation (hardcore depth)

Prefer `Result` / sealed types for expected failure in libraries; throw for true contract breaches. `runCatching` is convenient but easy to over-catch — rethrow CancellationException in coroutine contexts. Preserve causes when wrapping. Map low-level failures at boundaries into domain errors.

## Common Mistakes

- catch (t: Throwable) and swallow.
- Losing cause when wrapping.
- Using exceptions for normal empty results.

## Extra Credit / Hard Mode

1. Delete every function body in this module's labs. Re-implement **blind** after 48 hours.
2. Break one invariant on purpose; restore it with a failing-then-passing self-test.
3. Explain the module's production failure mode to a rubber duck.

## Checkpoint (answer aloud)

1. Result vs throw?
2. Why rethrow CancellationException?
3. What is a boundary mapping?


## Diagram

```text
Result<T> / sealed failure
  runCatching · fold · getOrElse
  exceptions for unexpected; Result for expected
```

## Labs

- `07-01` — runCatching boundary
- `07-02` — Cause chain wrap

```bash
./scripts/run-lab.sh 07-01
```

## Standards

**PRIMARY:** [Kotlin language specification](https://kotlinlang.org/spec/introduction.html) + [KEEP](https://github.com/Kotlin/KEEP).
Track catalog: [REFERENCES.md](../REFERENCES.md).
