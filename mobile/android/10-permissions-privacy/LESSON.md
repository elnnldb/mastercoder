# 10 — Permissions & Privacy

If you cannot teach this module aloud without scrolling, you do not own it yet.

## Mental model

```
permission gate · rationale · purpose strings for sensitive access
```

## Do This

1. Open each `src/Lab*.kt`. Read the **WHY** / **WORKED EXAMPLE** header.
2. Study the complete reference — predict each line before you run it.
3. Run from the android track root:

```bash
./scripts/run-lab.sh 10-01
./scripts/run-lab.sh 10-02
```

4. Wipe function bodies (keep signatures + `main` tests). Reimplement blind until green.

## What You Should See

- Each lab prints `OK lab_…` (or `OK labXX_…`).
- Requires `kotlinc` / `kotlin` on PATH (JDK 17+). No Android SDK for labs.

## Explanation (hardcore depth)

Permissions are a gate before capability. Rationale is UX copy; purpose strings
are why you access data — required for Play policy and user trust. Model grant/
deny/rationale as a state machine you can test without ActivityResult APIs.

## Common Mistakes

- Requesting permissions before explaining purpose.
- Hardcoding grant=true in tests that should cover deny paths.
- Accessing location/camera without a recorded purpose.

## Extra Credit / Hard Mode

1. Delete every function body in this module's labs. Re-implement **blind** after 48 hours.
2. Break one invariant on purpose; restore it with a failing-then-passing self-test.
3. Explain the module's production failure mode to a rubber duck.

## Checkpoint (answer aloud)

1. What states can the permission gate be in?
2. Why store purpose strings next to the permission?
3. What fails Play review if purpose is empty?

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

- `10-01` — Permission gate
- `10-02` — Privacy purpose

```bash
./scripts/run-lab.sh 10-01
```

## Standards

**PRIMARY:** [Android CDD](https://source.android.com/docs/compatibility/cdd) + [Play policies](https://play.google.com/about/developer-content-policy/) + Jetpack guidelines.
Track catalog: [REFERENCES.md](../REFERENCES.md).
