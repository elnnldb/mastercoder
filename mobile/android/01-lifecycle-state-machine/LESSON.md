# 01 — Lifecycle State Machine

If you cannot teach this module aloud without scrolling, you do not own it yet.

## Mental model

```
DESTROYED→CREATED→STARTED→RESUMED · illegal edges · fragment back stack
```

## Do This

1. Open each `src/Lab*.kt`. Read the **WHY** / **WORKED EXAMPLE** header.
2. Study the complete reference — predict each line before you run it.
3. Run from the android track root:

```bash
./scripts/run-lab.sh 01-01
./scripts/run-lab.sh 01-02
```

4. Wipe function bodies (keep signatures + `main` tests). Reimplement blind until green.

## What You Should See

- Each lab prints `OK lab_…` (or `OK labXX_…`).
- Requires `kotlinc` / `kotlin` on PATH (JDK 17+). No Android SDK for labs.

## Explanation (hardcore depth)

LifecycleOwner is a finite state machine. Illegal edges (resume without start) are
crashes or silent no-ops in the real framework — here `null` means illegal. Fragments
add a back-stack SM on top: push/pop must preserve which fragment is resumed.
Treat lifecycle as data you can unit-test, then wire observers on device.

## Common Mistakes

- Calling UI updates from CREATED as if RESUMED.
- Leaking collectors across ON_DESTROY.
- Modeling Fragment transactions without back-stack invariants.

## Extra Credit / Hard Mode

1. Delete every function body in this module's labs. Re-implement **blind** after 48 hours.
2. Break one invariant on purpose; restore it with a failing-then-passing self-test.
3. Explain the module's production failure mode to a rubber duck.

## Checkpoint (answer aloud)

1. Which transitions are illegal from DESTROYED?
2. What does ON_PAUSE do to the phase?
3. How does popBackStack restore resumed state?

## Diagram

```text
  Activity lifecycle (sketch)
  onCreate → onStart → onResume → onPause → onStop → onDestroy
```

## Labs

- `01-01` — Activity lifecycle SM
- `01-02` — Fragment backstack SM

```bash
./scripts/run-lab.sh 01-01
```

## Standards

**PRIMARY:** [Android CDD](https://source.android.com/docs/compatibility/cdd) + [Play policies](https://play.google.com/about/developer-content-policy/) + Jetpack guidelines.
Track catalog: [REFERENCES.md](../REFERENCES.md).
