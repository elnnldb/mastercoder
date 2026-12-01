# 07 — Persistence Repo

If you cannot teach this module aloud without scrolling, you do not own it yet.

## Mental model

```
NoteRepo port · in-memory map · DAO query = filter + order
```

## Do This

1. Open each `src/Lab*.kt`. Read the **WHY** / **WORKED EXAMPLE** header.
2. Study the complete reference — predict each line before you run it.
3. Run from the android track root:

```bash
./scripts/run-lab.sh 07-01
./scripts/run-lab.sh 07-02
```

4. Wipe function bodies (keep signatures + `main` tests). Reimplement blind until green.

## What You Should See

- Each lab prints `OK lab_…` (or `OK labXX_…`).
- Requires `kotlinc` / `kotlin` on PATH (JDK 17+). No Android SDK for labs.

## Explanation (hardcore depth)

Room is SQLite + codegen. Host tests use an in-memory NoteRepo. DAO 'queries'
are pure functions over collections until you need real SQL. The production adapter
implements the same port — UseCases never see Room types.

## Common Mistakes

- Coupling UseCases to @Dao interfaces.
- Skipping upsert idempotency.
- Unordered query results that break asserts.

## Extra Credit / Hard Mode

1. Delete every function body in this module's labs. Re-implement **blind** after 48 hours.
2. Break one invariant on purpose; restore it with a failing-then-passing self-test.
3. Explain the module's production failure mode to a rubber duck.

## Checkpoint (answer aloud)

1. What does upsert guarantee for the same id?
2. How does the DAO sketch order results?
3. What swaps InMemoryNoteRepo in production?

## Diagram

```text
  state change
       │
       ▼
  rebuild / diff widget|view tree
       │
       ▼
  render / commit
```

## Labs

- `07-01` — In-memory repo
- `07-02` — DAO query sketch

```bash
./scripts/run-lab.sh 07-01
```

## Standards

**PRIMARY:** [Android CDD](https://source.android.com/docs/compatibility/cdd) + [Play policies](https://play.google.com/about/developer-content-policy/) + Jetpack guidelines.
Track catalog: [REFERENCES.md](../REFERENCES.md).
