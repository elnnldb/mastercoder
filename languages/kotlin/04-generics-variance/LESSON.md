# 04 — Generics & Variance

If you cannot teach this module aloud without scrolling, you do not own it yet.

## Mental model

```
out (covariant) · in (contravariant) · star projection
declaration-site variance · Nothing / Any
```

## Do This

1. Open each `src/Lab*.kt`. Read the **WHY** / **WORKED EXAMPLE** header.
2. Study the complete reference — predict each line before you run it.
3. Run from the kotlin track root:

```bash
./scripts/run-lab.sh 04-01
./scripts/run-lab.sh 04-02
```

4. Wipe function bodies (keep signatures + `main` tests). Reimplement blind until green.

## What You Should See

- Each lab prints `OK lab_XX_YY`.
- Requires `kotlinc` / `kotlin` on PATH (JDK 17+). No Gradle required for labs.

## Explanation (hardcore depth)

Kotlin has declaration-site variance: `out T` producers, `in T` consumers. Use `out` on read-only producers (List), `in` on consumers (Comparator). Star projection `*` is opaque. Prefer reified type params on inline functions when you need runtime type checks. `Nothing` is the subtype of all types — useful in sealed Err branches.

## Common Mistakes

- Ignoring variance and forcing unsafe casts.
- MutableList declared out T.
- Reified without inline.

## Extra Credit / Hard Mode

1. Delete every function body in this module's labs. Re-implement **blind** after 48 hours.
2. Break one invariant on purpose; restore it with a failing-then-passing self-test.
3. Explain the module's production failure mode to a rubber duck.

## Checkpoint (answer aloud)

1. Why is MutableList invariant?
2. out vs in in one sentence?
3. What is Nothing for?


## Diagram

```text
out T (producer/covariant)   in T (consumer/contravariant)
  List<out T> · Comparator<in T>
  star projections · reified inline
```

## Labs

- `04-01` — Producer out Box
- `04-02` — in Comparator

```bash
./scripts/run-lab.sh 04-01
```

## Standards

**PRIMARY:** [Kotlin language specification](https://kotlinlang.org/spec/introduction.html) + [KEEP](https://github.com/Kotlin/KEEP).
Track catalog: [REFERENCES.md](../REFERENCES.md).
