# 13 — Build — Maven & Gradle

If you cannot teach this module aloud without scrolling, you do not own it yet.

## Mental model

```
classpath · modules · dependency scopes · reproducible builds
wrapper locks tool version · BOM for aligned deps
```

## Do This

1. Open each `src/lab_13_*.java`. Read the **WHY** / **WORKED EXAMPLE** header.
2. Study the complete reference — predict each line before you run it.
3. Run from the java track root:

```bash
./scripts/run-lab.sh 13-01
./scripts/run-lab.sh 13-02
```

4. Wipe method bodies (keep signatures + `main` tests). Reimplement blind until green.

## What You Should See

- Each lab prints `OK lab_XX_YY`.
- No exotic deps — only `javac` / `java` via the Makefile.

## Explanation (hardcore depth)

Build tools own the classpath. Understand compile/runtime/test scopes. Lock versions with wrappers (`mvnw`/`gradlew`) so CI matches laptops. Prefer BOMs for aligned dependency sets. Multi-module builds isolate API vs impl. This track's Makefile is intentionally minimal — know when to graduate to Gradle/Maven for real libraries.

## Common Mistakes

- Committing without wrapper on library repos.
- compile-scope for test-only jars.
- Floating `latest` versions.

## Extra Credit / Hard Mode

1. Delete every method body in this module's labs. Re-implement **blind** after 48 hours.
2. Break one invariant on purpose; restore it with a failing-then-passing self-test.
3. Explain the module's production failure mode to a rubber duck.

## Checkpoint (answer aloud)

1. Why commit the Gradle wrapper?
2. compile vs runtime vs test scope?
3. What does a BOM solve?


## Diagram

```text
build.gradle / pom.xml
       │
  resolve deps ──▶ compile ──▶ test ──▶ package
  plugins · multi-module · publish
```

## Labs

- `13-01` — Classpath mental model
- `13-02` — Semver bump rules

```bash
./scripts/run-lab.sh 13-01
```

## Standards

**PRIMARY:** [JLS](https://docs.oracle.com/javase/specs/jls/se21/html/index.html) + [JVMS](https://docs.oracle.com/javase/specs/jvms/se21/html/index.html).
Track catalog: [REFERENCES.md](../REFERENCES.md).
