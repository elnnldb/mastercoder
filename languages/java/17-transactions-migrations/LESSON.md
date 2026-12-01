# 17 — Transactions & Migrations

If you cannot teach this module aloud without scrolling, you do not own it yet.

## Mental model

```
tx begin → work → commit | rollback
versioned migrations · applied once · ordered by version
```

## Do This

1. Open each `src/Lab17_*.java`. Read the **WHY** / **WORKED EXAMPLE** header.
2. Study the complete reference — predict each line before you run it.
3. Run from the java track root:

```bash
./scripts/run-lab.sh 17-01
./scripts/run-lab.sh 17-02
```

4. Wipe method bodies (keep signatures + `main` tests). Reimplement blind until green.

## What You Should See

- Each lab prints `OK lab_XX_YY`.
- No exotic deps — only `javac` / `java` via the Makefile.

## Explanation (hardcore depth)

Transactional boundaries keep multi-step writes atomic. Without them, partial failure leaves corrupt state. Schema/data migrations must be versioned, ordered, and recorded so they run exactly once. Fail a migration → stop; never skip versions silently.

## Common Mistakes

- Autocommit every write (no atomic multi-step).
- Migrations without an applied-versions ledger.
- Editing an already-applied migration instead of adding a new version.

## Extra Credit / Hard Mode

1. Delete every method body in this module's labs. Re-implement **blind** after 48 hours.
2. Break one invariant on purpose; restore it with a failing-then-passing self-test.
3. Explain the module's production failure mode to a rubber duck.

## Checkpoint (answer aloud)

1. What rolls back on exception inside a tx?
2. Why record applied migration versions?
3. What happens if migration V3 fails after V2 committed?


## Diagram

```text
begin ──▶ work ──▶ commit | rollback
  isolation levels · idempotent migrations
  schema version ──▶ migrate up/down
```

## Labs

- `17-01` — File-backed transaction boundaries
- `17-02` — Versioned migration runner

```bash
./scripts/run-lab.sh 17-01
```

## Standards

**PRIMARY:** [JLS](https://docs.oracle.com/javase/specs/jls/se21/html/index.html) + [JVMS](https://docs.oracle.com/javase/specs/jvms/se21/html/index.html).
Track catalog: [REFERENCES.md](../REFERENCES.md).
