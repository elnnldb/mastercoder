# 15 — Play Delivery

If you cannot teach this module aloud without scrolling, you do not own it yet.

## Mental model

```
versionCode monotonic · AAB mental model · staged % + halt on crash rate
```

## Do This

1. Open each `src/Lab*.kt`. Read the **WHY** / **WORKED EXAMPLE** header.
2. Study the complete reference — predict each line before you run it.
3. Run from the android track root:

```bash
./scripts/run-lab.sh 15-01
./scripts/run-lab.sh 15-02
```

4. Wipe function bodies (keep signatures + `main` tests). Reimplement blind until green.

## What You Should See

- Each lab prints `OK lab_…` (or `OK labXX_…`).
- Requires `kotlinc` / `kotlin` on PATH (JDK 17+). No Android SDK for labs.

## Explanation (hardcore depth)

Play requires increasing versionCode. App Bundles split APKs by ABI/density —
you still think in one versionCode. Staged rollout: raise % only if crash rate
stays under threshold; halt early or eat a bad release.

## Common Mistakes

- Reusing versionCode across uploads.
- Jumping to 100% with rising crash rate.
- Confusing versionName marketing string with versionCode.

## Extra Credit / Hard Mode

1. Delete every function body in this module's labs. Re-implement **blind** after 48 hours.
2. Break one invariant on purpose; restore it with a failing-then-passing self-test.
3. Explain the module's production failure mode to a rubber duck.

## Checkpoint (answer aloud)

1. Must versionCode always increase?
2. When shouldHalt fire at 10%?
3. What is nextStage after 10%?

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

- `15-01` — Version codes / bundle
- `15-02` — Staged rollout

```bash
./scripts/run-lab.sh 15-01
```

## Standards

**PRIMARY:** [Android CDD](https://source.android.com/docs/compatibility/cdd) + [Play policies](https://play.google.com/about/developer-content-policy/) + Jetpack guidelines.
Track catalog: [REFERENCES.md](../REFERENCES.md).
