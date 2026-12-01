# 02 — Compose State Holders

If you cannot teach this module aloud without scrolling, you do not own it yet.

## Mental model

```
intent → holder → state · derived values · UI is a thin renderer
```

## Do This

1. Open each `src/Lab*.kt`. Read the **WHY** / **WORKED EXAMPLE** header.
2. Study the complete reference — predict each line before you run it.
3. Run from the android track root:

```bash
./scripts/run-lab.sh 02-01
./scripts/run-lab.sh 02-02
```

4. Wipe function bodies (keep signatures + `main` tests). Reimplement blind until green.

## What You Should See

- Each lab prints `OK lab_…` (or `OK labXX_…`).
- Requires `kotlinc` / `kotlin` on PATH (JDK 17+). No Android SDK for labs.

## Explanation (hardcore depth)

Compose recomposes from state. Put logic in testable holders (or ViewModels), not
inside @Composable. Derived state is a pure function of source state — recompute, do
not duplicate. Host tests assert holder transitions without a Compose runtime.

## Common Mistakes

- Putting business rules only inside Composables.
- Duplicating derived values instead of computing them.
- Mutating holder state from multiple uncoordinated call sites.

## Extra Credit / Hard Mode

1. Delete every function body in this module's labs. Re-implement **blind** after 48 hours.
2. Break one invariant on purpose; restore it with a failing-then-passing self-test.
3. Explain the module's production failure mode to a rubber duck.

## Checkpoint (answer aloud)

1. Why test holders without Compose?
2. What is an Intent in this holder pattern?
3. When should derived state recompute?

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

- `02-01` — State holder
- `02-02` — Derived state

```bash
./scripts/run-lab.sh 02-01
```

## Standards

**PRIMARY:** [Android CDD](https://source.android.com/docs/compatibility/cdd) + [Play policies](https://play.google.com/about/developer-content-policy/) + Jetpack guidelines.
Track catalog: [REFERENCES.md](../REFERENCES.md).
