# 00 — Null Safety

If you cannot teach this module aloud without scrolling, you do not own it yet.

## Mental model

```
T vs T? · smart cast · !! is a cast
elvis ?: · requireNotNull · platform types from Java
```

## Do This

1. Open each `src/Lab*.kt`. Read the **WHY** / **WORKED EXAMPLE** header.
2. Study the complete reference — predict each line before you run it.
3. Run from the kotlin track root:

```bash
./scripts/run-lab.sh 00-01
./scripts/run-lab.sh 00-02
```

4. Wipe function bodies (keep signatures + `main` tests). Reimplement blind until green.

## What You Should See

- Each lab prints `OK lab_XX_YY`.
- Requires `kotlinc` / `kotlin` on PATH (JDK 17+). No Gradle required for labs.

## Explanation (hardcore depth)

Kotlin's null safety is a type-system feature. After `if (x != null)`, locals smart-cast to T; **mutable properties do not** reliably smart-cast across statements. Prefer `?.`, `?:`, and early returns over `!!`. Platform types from Java (`String!`) are a foot-gun — assert or convert at the boundary. `lateinit` is for two-phase init; reading early throws.

## Common Mistakes

- Sprinkling !! to silence the compiler.
- Expecting smart casts on var properties.
- Trusting Java APIs as non-null without checks.

## Extra Credit / Hard Mode

1. Delete every function body in this module's labs. Re-implement **blind** after 48 hours.
2. Break one invariant on purpose; restore it with a failing-then-passing self-test.
3. Explain the module's production failure mode to a rubber duck.

## Checkpoint (answer aloud)

1. When does smart cast fail?
2. What does !! actually do at runtime?
3. How do you tame a platform type?


## Diagram

```text
T? ──▶ ?. / ?: / !! / requireNotNull ──▶ T
  platform types from Java · smart casts
```

## Labs

- `00-01` — Null promotion & elvis
- `00-02` — lateinit & definite assign

```bash
./scripts/run-lab.sh 00-01
```

## Standards

**PRIMARY:** [Kotlin language specification](https://kotlinlang.org/spec/introduction.html) + [KEEP](https://github.com/Kotlin/KEEP).
Track catalog: [REFERENCES.md](../REFERENCES.md).
