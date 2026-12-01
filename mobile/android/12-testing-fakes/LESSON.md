# 12 — Testing Fakes

If you cannot teach this module aloud without scrolling, you do not own it yet.

## Mental model

```
FakeClock · FakeRepo · SpyLogger · assert interactions
```

## Do This

1. Open each `src/Lab*.kt`. Read the **WHY** / **WORKED EXAMPLE** header.
2. Study the complete reference — predict each line before you run it.
3. Run from the android track root:

```bash
./scripts/run-lab.sh 12-01
./scripts/run-lab.sh 12-02
```

4. Wipe function bodies (keep signatures + `main` tests). Reimplement blind until green.

## What You Should See

- Each lab prints `OK lab_…` (or `OK labXX_…`).
- Requires `kotlinc` / `kotlin` on PATH (JDK 17+). No Android SDK for labs.

## Explanation (hardcore depth)

Fakes are working implementations with control knobs. Spies record calls for
assertions. Prefer fakes over mocks for repositories — behavior stays real.
Deterministic clocks make time-based logic host-testable.

## Common Mistakes

- Using real wall-clock time in unit tests.
- Over-mocking until tests assert nothing useful.
- Spies that mutate production logger state.

## Extra Credit / Hard Mode

1. Delete every function body in this module's labs. Re-implement **blind** after 48 hours.
2. Break one invariant on purpose; restore it with a failing-then-passing self-test.
3. Explain the module's production failure mode to a rubber duck.

## Checkpoint (answer aloud)

1. Why inject Clock instead of System.currentTimeMillis?
2. What does the spy assert after a failed load?
3. Fake vs stub vs spy — one sentence each?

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

- `12-01` — Fake clock/repo
- `12-02` — Spy logger

```bash
./scripts/run-lab.sh 12-01
```

## Standards

**PRIMARY:** [Android CDD](https://source.android.com/docs/compatibility/cdd) + [Play policies](https://play.google.com/about/developer-content-policy/) + Jetpack guidelines.
Track catalog: [REFERENCES.md](../REFERENCES.md).
