# 11 — Architecture Clean + MVI

If you cannot teach this module aloud without scrolling, you do not own it yet.

## Mental model

```
domain ← ports · intent → reduce → state · pure reducer
```

## Do This

1. Open each `src/Lab*.kt`. Read the **WHY** / **WORKED EXAMPLE** header.
2. Study the complete reference — predict each line before you run it.
3. Run from the android track root:

```bash
./scripts/run-lab.sh 11-01
./scripts/run-lab.sh 11-02
```

4. Wipe function bodies (keep signatures + `main` tests). Reimplement blind until green.

## What You Should See

- Each lab prints `OK lab_…` (or `OK labXX_…`).
- Requires `kotlinc` / `kotlin` on PATH (JDK 17+). No Android SDK for labs.

## Explanation (hardcore depth)

Clean: domain depends on ports, not frameworks. MVI: intents reduce to new
state as a pure function — easy to host-test. Side effects live outside reduce
(UseCase calls), then feed Loaded/Failed intents back in.

## Common Mistakes

- Doing I/O inside reduce.
- Letting UI call repositories directly.
- Mutable shared state outside the reducer.

## Extra Credit / Hard Mode

1. Delete every function body in this module's labs. Re-implement **blind** after 48 hours.
2. Break one invariant on purpose; restore it with a failing-then-passing self-test.
3. Explain the module's production failure mode to a rubber duck.

## Checkpoint (answer aloud)

1. Which layer owns the UseCase?
2. Is reduce allowed to call the network?
3. How does Loading become Success?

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

- `11-01` — Clean layers
- `11-02` — MVI reducer

```bash
./scripts/run-lab.sh 11-01
```

## Standards

**PRIMARY:** [Android CDD](https://source.android.com/docs/compatibility/cdd) + [Play policies](https://play.google.com/about/developer-content-policy/) + Jetpack guidelines.
Track catalog: [REFERENCES.md](../REFERENCES.md).
