# 14 — Library Delivery

If you cannot teach this module aloud without scrolling, you do not own it yet.

## Mental model

```
minimal API · semver · explicit API mode
publish hygiene · hide internals
```

## Do This

1. Open each `src/Lab*.kt`. Read the **WHY** / **WORKED EXAMPLE** header.
2. Study the complete reference — predict each line before you run it.
3. Run from the kotlin track root:

```bash
./scripts/run-lab.sh 14-01
./scripts/run-lab.sh 14-02
```

4. Wipe function bodies (keep signatures + `main` tests). Reimplement blind until green.

## What You Should See

- Each lab prints `OK lab_XX_YY`.
- Requires `kotlinc` / `kotlin` on PATH (JDK 17+). No Gradle required for labs.

## Explanation (hardcore depth)

Ship a tiny public API. Prefer `internal`/`private`. Binary compatibility matters — consider explicit API mode in Gradle. Document invariants. Major bumps for breaks.

## Common Mistakes

- Public everything.
- Exposing internal DTOs.
- Silent breaking minors.

## Extra Credit / Hard Mode

1. Delete every function body in this module's labs. Re-implement **blind** after 48 hours.
2. Break one invariant on purpose; restore it with a failing-then-passing self-test.
3. Explain the module's production failure mode to a rubber duck.

## Checkpoint (answer aloud)

1. What is public surface?
2. When major bump?
3. Why internal?


## Diagram

```text
src ──▶ build ──▶ package ──▶ registry
                 │         │
              version    API surface
              semver     (public vs internal)
```

## Labs

- `14-01` — Minimal API Stats
- `14-02` — API compat check

```bash
./scripts/run-lab.sh 14-01
```

## Standards

**PRIMARY:** [Kotlin language specification](https://kotlinlang.org/spec/introduction.html) + [KEEP](https://github.com/Kotlin/KEEP).
Track catalog: [REFERENCES.md](../REFERENCES.md).
