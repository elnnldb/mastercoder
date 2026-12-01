# 00 — Android Mindset

If you cannot teach this module aloud without scrolling, you do not own it yet.

## Mental model

```
process importance · LMK · task affinity · back stack ownership
```

## Do This

1. Open each `src/Lab*.kt`. Read the **WHY** / **WORKED EXAMPLE** header.
2. Study the complete reference — predict each line before you run it.
3. Run from the android track root:

```bash
./scripts/run-lab.sh 00-01
./scripts/run-lab.sh 00-02
```

4. Wipe function bodies (keep signatures + `main` tests). Reimplement blind until green.

## What You Should See

- Each lab prints `OK lab_…` (or `OK labXX_…`).
- Requires `kotlinc` / `kotlin` on PATH (JDK 17+). No Android SDK for labs.

## Explanation (hardcore depth)

Android kills processes by importance, not fairness. Foreground > visible > service >
cached > empty. Mis-modeling importance means your sync dies mid-write. Task affinity
controls which task an Activity joins — wrong affinity fragments the back stack users
expect. Own these before Compose.

## Common Mistakes

- Assuming cached processes are 'safe' for pending work.
- Ignoring task affinity when launching Activities from notifications.
- Coupling domain logic to Application / Context so host tests cannot run.

## Extra Credit / Hard Mode

1. Delete every function body in this module's labs. Re-implement **blind** after 48 hours.
2. Break one invariant on purpose; restore it with a failing-then-passing self-test.
3. Explain the module's production failure mode to a rubber duck.

## Checkpoint (answer aloud)

1. Why is FOREGROUND ranked above SERVICE for LMK?
2. What does mismatched task affinity do to the back stack?
3. What is host-testable vs device-only in this track?

## Diagram

```text
  OS / framework event
       │
       ▼
  app state
       │
       ▼
  UI tree render
```

## Labs

- `00-01` — Process importance model
- `00-02` — Task affinity sketch

```bash
./scripts/run-lab.sh 00-01
```

## Standards

**PRIMARY:** [Android CDD](https://source.android.com/docs/compatibility/cdd) + [Play policies](https://play.google.com/about/developer-content-policy/) + Jetpack guidelines.
Track catalog: [REFERENCES.md](../REFERENCES.md).
