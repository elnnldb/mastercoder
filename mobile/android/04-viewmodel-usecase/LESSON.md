# 04 — ViewModel + UseCase

If you cannot teach this module aloud without scrolling, you do not own it yet.

## Mental model

```
VM → UseCase → Repository port · SavedState key/value sketch
```

## Do This

1. Open each `src/Lab*.kt`. Read the **WHY** / **WORKED EXAMPLE** header.
2. Study the complete reference — predict each line before you run it.
3. Run from the android track root:

```bash
./scripts/run-lab.sh 04-01
./scripts/run-lab.sh 04-02
```

4. Wipe function bodies (keep signatures + `main` tests). Reimplement blind until green.

## What You Should See

- Each lab prints `OK lab_…` (or `OK labXX_…`).
- Requires `kotlinc` / `kotlin` on PATH (JDK 17+). No Android SDK for labs.

## Explanation (hardcore depth)

ViewModels survive config change; UseCases own domain orchestration; Repositories
are ports with fakes. SavedState is a key/value bag you restore after process death —
sketch it as a map, not AndroidX SavedStateHandle, for host tests.

## Common Mistakes

- Putting network calls directly in the ViewModel forever.
- Concrete Room/Retrofit types inside the UseCase.
- Forgetting process-death restoration of UI-critical keys.

## Extra Credit / Hard Mode

1. Delete every function body in this module's labs. Re-implement **blind** after 48 hours.
2. Break one invariant on purpose; restore it with a failing-then-passing self-test.
3. Explain the module's production failure mode to a rubber duck.

## Checkpoint (answer aloud)

1. Who calls whom: VM, UC, Repo?
2. Why is FakeUserRepo enough for lab 04-01?
3. What survives process death vs config change?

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

- `04-01` — ViewModel + UseCase
- `04-02` — SavedState sketch

```bash
./scripts/run-lab.sh 04-01
```

## Standards

**PRIMARY:** [Android CDD](https://source.android.com/docs/compatibility/cdd) + [Play policies](https://play.google.com/about/developer-content-policy/) + Jetpack guidelines.
Track catalog: [REFERENCES.md](../REFERENCES.md).
