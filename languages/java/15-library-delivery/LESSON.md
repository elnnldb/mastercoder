# 15 — Library Delivery

If you cannot teach this module aloud without scrolling, you do not own it yet.

## Mental model

```
minimal public API · semver · javadoc · module-info sketch
no breaking exports · semantic versioning is product
```

## Do This

1. Open each `src/lab_15_*.java`. Read the **WHY** / **WORKED EXAMPLE** header.
2. Study the complete reference — predict each line before you run it.
3. Run from the java track root:

```bash
./scripts/run-lab.sh 15-01
./scripts/run-lab.sh 15-02
```

4. Wipe method bodies (keep signatures + `main` tests). Reimplement blind until green.

## What You Should See

- Each lab prints `OK lab_XX_YY`.
- No exotic deps — only `javac` / `java` via the Makefile.

## Explanation (hardcore depth)

Shipping a library means owning a public API forever (semver). Prefer package-private by default; export only stable types. Document invariants. Avoid exposing mutable internals. Consider JPMS `module-info` for strong encapsulation. Provide a narrow facade. Breaking changes require major bumps and migration notes.

## Common Mistakes

- Public everything for convenience.
- Exposing internal DTOs as API.
- Silent breaking changes as minor bumps.

## Extra Credit / Hard Mode

1. Delete every method body in this module's labs. Re-implement **blind** after 48 hours.
2. Break one invariant on purpose; restore it with a failing-then-passing self-test.
3. Explain the module's production failure mode to a rubber duck.

## Checkpoint (answer aloud)

1. What belongs in the public surface?
2. When is a major bump required?
3. Why hide constructors behind factories?


## Diagram

```text
src ──▶ build ──▶ package ──▶ registry
                 │         │
              version    API surface
              semver     (public vs internal)
```

## Labs

- `15-01` — Minimal API surface
- `15-02` — Compatibility check

```bash
./scripts/run-lab.sh 15-01
```

## Standards

**PRIMARY:** [JLS](https://docs.oracle.com/javase/specs/jls/se21/html/index.html) + [JVMS](https://docs.oracle.com/javase/specs/jvms/se21/html/index.html).
Track catalog: [REFERENCES.md](../REFERENCES.md).
