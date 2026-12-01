# 12 — Gradle Toolchain

If you cannot teach this module aloud without scrolling, you do not own it yet.

## Mental model

```
wrapper · toolchains · source sets · version catalogs
reproducible CI = locked Gradle + JDK
```

## Do This

1. Open each `src/Lab*.kt`. Read the **WHY** / **WORKED EXAMPLE** header.
2. Study the complete reference — predict each line before you run it.
3. Run from the kotlin track root:

```bash
./scripts/run-lab.sh 12-01
./scripts/run-lab.sh 12-02
```

4. Wipe function bodies (keep signatures + `main` tests). Reimplement blind until green.

## What You Should See

- Each lab prints `OK lab_XX_YY`.
- Requires `kotlinc` / `kotlin` on PATH (JDK 17+). No Gradle required for labs.

## Explanation (hardcore depth)

Commit the Gradle wrapper. Use Java toolchains so CI JDK matches. Version catalogs centralize coordinates. This track stays Makefile-first for labs; know when Gradle earns its keep (multi-module, KMP, publishing).

## Common Mistakes

- No wrapper in repo.
- Floating dependency versions.
- Compiling tests into main.

## Extra Credit / Hard Mode

1. Delete every function body in this module's labs. Re-implement **blind** after 48 hours.
2. Break one invariant on purpose; restore it with a failing-then-passing self-test.
3. Explain the module's production failure mode to a rubber duck.

## Checkpoint (answer aloud)

1. Why wrapper?
2. What is a toolchain?
3. catalog vs hard-coded coords?


## Diagram

```text
settings.gradle · build.gradle.kts
       │
  resolve ──▶ compileKotlin ──▶ test ──▶ publish
  toolchains · versions catalog · multiplatform
```

## Labs

- `12-01` — Classpath first-wins
- `12-02` — Semver bump

```bash
./scripts/run-lab.sh 12-01
```

## Standards

**PRIMARY:** [Kotlin language specification](https://kotlinlang.org/spec/introduction.html) + [KEEP](https://github.com/Kotlin/KEEP).
Track catalog: [REFERENCES.md](../REFERENCES.md).
