# 01 — OOP + FP

If you cannot teach this module aloud without scrolling, you do not own it yet.

## Mental model

```
data class · sealed · object · extension
let/run/also/apply · pure transforms at core
```

## Do This

1. Open each `src/Lab*.kt`. Read the **WHY** / **WORKED EXAMPLE** header.
2. Study the complete reference — predict each line before you run it.
3. Run from the kotlin track root:

```bash
./scripts/run-lab.sh 01-01
./scripts/run-lab.sh 01-02
```

4. Wipe function bodies (keep signatures + `main` tests). Reimplement blind until green.

## What You Should See

- Each lab prints `OK lab_XX_YY`.
- Requires `kotlinc` / `kotlin` on PATH (JDK 17+). No Gradle required for labs.

## Explanation (hardcore depth)

Kotlin blends OOP and FP: data classes for values, sealed hierarchies for algebraic sum types, objects for singletons, extensions for non-invasive APIs. Scope functions are readability tools — pick by return value (`let`/`run` return transform; `also`/`apply` return receiver). Prefer immutability (`val`, copy) in domain cores.

## Common Mistakes

- Mutable data classes with public vars everywhere.
- Deep inheritance instead of sealed + when.
- Nesting five scope functions for style points.

## Extra Credit / Hard Mode

1. Delete every function body in this module's labs. Re-implement **blind** after 48 hours.
2. Break one invariant on purpose; restore it with a failing-then-passing self-test.
3. Explain the module's production failure mode to a rubber duck.

## Checkpoint (answer aloud)

1. data class vs class?
2. When extension over member?
3. let vs also?


## Diagram

```text
data class · sealed · object
  higher-order functions · extension functions
  OOP structure + FP transforms
```

## Labs

- `01-01` — Sealed result + when
- `01-02` — Extensions + scope

```bash
./scripts/run-lab.sh 01-01
```

## Standards

**PRIMARY:** [Kotlin language specification](https://kotlinlang.org/spec/introduction.html) + [KEEP](https://github.com/Kotlin/KEEP).
Track catalog: [REFERENCES.md](../REFERENCES.md).
