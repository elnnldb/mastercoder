# 05 — Coroutines Flow

If you cannot teach this module aloud without scrolling, you do not own it yet.

## Mental model

```
cold Flow · reduce · SharedFlow replay=0 one-shot events · runBlocking tests
```

## Do This

1. Open each `src/Lab*.kt`. Read the **WHY** / **WORKED EXAMPLE** header.
2. Study the complete reference — predict each line before you run it.
3. Run from the android track root:

```bash
./scripts/run-lab.sh 05-01
./scripts/run-lab.sh 05-02
```

4. Wipe function bodies (keep signatures + `main` tests). Reimplement blind until green.

## What You Should See

- Each lab prints `OK lab_…` (or `OK labXX_…`).
- Requires `kotlinc` / `kotlin` on PATH (JDK 17+). No Android SDK for labs.

## Explanation (hardcore depth)

Cold Flows start on collect. SharedFlow with replay=0 models one-shot UI events
(nav, snackbar). Host tests use runBlocking — never Dispatchers.Main. Cancellation
and structured concurrency still apply; Android scopes come later as adapters.

## Common Mistakes

- Collecting Flows forever without lifecycle awareness (on device).
- Using StateFlow when you needed a one-shot event.
- Blocking the main thread instead of testing under runBlocking.

## Extra Credit / Hard Mode

1. Delete every function body in this module's labs. Re-implement **blind** after 48 hours.
2. Break one invariant on purpose; restore it with a failing-then-passing self-test.
3. Explain the module's production failure mode to a rubber duck.

## Checkpoint (answer aloud)

1. Cold vs hot: when does work start?
2. Why replay=0 for UI events?
3. Why is runBlocking OK in host labs?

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

- `05-01` — Flow collect/reduce
- `05-02` — SharedFlow events

```bash
./scripts/run-lab.sh 05-01
```

## Standards

**PRIMARY:** [Android CDD](https://source.android.com/docs/compatibility/cdd) + [Play policies](https://play.google.com/about/developer-content-policy/) + Jetpack guidelines.
Track catalog: [REFERENCES.md](../REFERENCES.md).
