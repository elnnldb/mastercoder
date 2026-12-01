# 08 — Background Work Sketch


> **FIDELITY:** Teaching sketch / host façade — synthetic fixtures; **not** wire-compatible with production SDKs, appliances, or live systems unless a lab explicitly says otherwise.

If you cannot teach this module aloud without scrolling, you do not own it yet.

## Mental model

```
unique work by name · constraints · exponential backoff with cap
```

## Do This

1. Open each `src/Lab*.kt`. Read the **WHY** / **WORKED EXAMPLE** header.
2. Study the complete reference — predict each line before you run it.
3. Run from the android track root:

```bash
./scripts/run-lab.sh 08-01
./scripts/run-lab.sh 08-02
```

4. Wipe function bodies (keep signatures + `main` tests). Reimplement blind until green.

## What You Should See

- Each lab prints `OK lab_…` (or `OK labXX_…`).
- Requires `kotlinc` / `kotlin` on PATH (JDK 17+). No Android SDK for labs.

## Explanation (hardcore depth)

WorkManager is a scheduler. Model WorkRequest as data; uniqueness replaces prior
work by name. Constraints (wifi/charging) gate execution. Backoff doubles until a
cap — battery abuse starts when you ignore both.

## Common Mistakes

- Enqueueing unbounded duplicate unique work names incorrectly.
- No backoff on flaky network work.
- Running constrained work without checking constraints.

## Extra Credit / Hard Mode

1. Delete every function body in this module's labs. Re-implement **blind** after 48 hours.
2. Break one invariant on purpose; restore it with a failing-then-passing self-test.
3. Explain the module's production failure mode to a rubber duck.

## Checkpoint (answer aloud)

1. What happens on second enqueueUnique with the same name?
2. When does nextBackoff hit the cap?
3. Which constraints fail if wifi is down?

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

- `08-01` — Work request model
- `08-02` — Constraints/backoff

```bash
./scripts/run-lab.sh 08-01
```

## Standards

**PRIMARY:** [Android CDD](https://source.android.com/docs/compatibility/cdd) + [Play policies](https://play.google.com/about/developer-content-policy/) + Jetpack guidelines.
Track catalog: [REFERENCES.md](../REFERENCES.md).
