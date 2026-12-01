# 03 — Collections

If you cannot teach this module aloud without scrolling, you do not own it yet.

## Mental model

```
List/Set/Map · mutable vs read-only views
sequences lazy · associate/groupBy
```

## Do This

1. Open each `src/Lab*.kt`. Read the **WHY** / **WORKED EXAMPLE** header.
2. Study the complete reference — predict each line before you run it.
3. Run from the kotlin track root:

```bash
./scripts/run-lab.sh 03-01
./scripts/run-lab.sh 03-02
```

4. Wipe function bodies (keep signatures + `main` tests). Reimplement blind until green.

## What You Should See

- Each lab prints `OK lab_XX_YY`.
- Requires `kotlinc` / `kotlin` on PATH (JDK 17+). No Gradle required for labs.

## Explanation (hardcore depth)

Kotlin read-only `List` is a view contract (may still be mutable underneath). Prefer `listOf`/`buildList` and copy-on-write discipline at boundaries. Sequences are lazy — use for long pipelines; eager lists for small data. `groupBy`/`associate` replace manual nested maps.

## Common Mistakes

- Assuming read-only List is deeply immutable.
- Building huge intermediate lists instead of Sequence.
- Mutating a list while iterating.

## Extra Credit / Hard Mode

1. Delete every function body in this module's labs. Re-implement **blind** after 48 hours.
2. Break one invariant on purpose; restore it with a failing-then-passing self-test.
3. Explain the module's production failure mode to a rubber duck.

## Checkpoint (answer aloud)

1. List vs MutableList vs Sequence?
2. When groupBy over fold?
3. What does toList() force on a Sequence?


## Diagram

```text
Collection
  ├─ sequence: index / iterate
  ├─ map:      key → value
  └─ set:      unique membership
  grow · shrink · iterate · transform
```

## Labs

- `03-01` — Frequencies & groupBy
- `03-02` — Sequence pipeline

```bash
./scripts/run-lab.sh 03-01
```

## Standards

**PRIMARY:** [Kotlin language specification](https://kotlinlang.org/spec/introduction.html) + [KEEP](https://github.com/Kotlin/KEEP).
Track catalog: [REFERENCES.md](../REFERENCES.md).
