# 14 — Production ANR / Crash

If you cannot teach this module aloud without scrolling, you do not own it yet.

## Mental model

```
main-thread budget · frame samples · crash fingerprint grouping
```

## Do This

1. Open each `src/Lab*.kt`. Read the **WHY** / **WORKED EXAMPLE** header.
2. Study the complete reference — predict each line before you run it.
3. Run from the android track root:

```bash
./scripts/run-lab.sh 14-01
./scripts/run-lab.sh 14-02
```

4. Wipe function bodies (keep signatures + `main` tests). Reimplement blind until green.

## What You Should See

- Each lab prints `OK lab_…` (or `OK labXX_…`).
- Requires `kotlinc` / `kotlin` on PATH (JDK 17+). No Android SDK for labs.

## Explanation (hardcore depth)

ANRs are main-thread work past budget (~5s input, jank much earlier). Fingerprint
crashes by top frames so duplicates group in triage. Own budgets and fingerprints
before dashboards — they are pure functions over samples and stacks.

## Common Mistakes

- Doing disk/network on the main thread 'just once'.
- Fingerprinting on full message text (noise).
- Ignoring frame samples over 16ms until users churn.

## Extra Credit / Hard Mode

1. Delete every function body in this module's labs. Re-implement **blind** after 48 hours.
2. Break one invariant on purpose; restore it with a failing-then-passing self-test.
3. Explain the module's production failure mode to a rubber duck.

## Checkpoint (answer aloud)

1. When does exceedsMainBudget return true?
2. What goes into a crash fingerprint?
3. How do fingerprints help staged rollouts?

## Diagram

```text
  failure symptom
       │
       ▼
  reproduce + capture (log / core / bt)
       │
       ▼
  narrow → fix → regression check
```

## Labs

- `14-01` — Main-thread budget
- `14-02` — Crash fingerprint

```bash
./scripts/run-lab.sh 14-01
```

## Standards

**PRIMARY:** [Android CDD](https://source.android.com/docs/compatibility/cdd) + [Play policies](https://play.google.com/about/developer-content-policy/) + Jetpack guidelines.
Track catalog: [REFERENCES.md](../REFERENCES.md).
