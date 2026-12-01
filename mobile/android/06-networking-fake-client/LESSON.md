# 06 — Networking Fake Client

If you cannot teach this module aloud without scrolling, you do not own it yet.

## Mental model

```
HttpClient port · stub map · HTTP → domain error at the boundary
```

## Do This

1. Open each `src/Lab*.kt`. Read the **WHY** / **WORKED EXAMPLE** header.
2. Study the complete reference — predict each line before you run it.
3. Run from the android track root:

```bash
./scripts/run-lab.sh 06-01
./scripts/run-lab.sh 06-02
```

4. Wipe function bodies (keep signatures + `main` tests). Reimplement blind until green.

## What You Should See

- Each lab prints `OK lab_…` (or `OK labXX_…`).
- Requires `kotlinc` / `kotlin` on PATH (JDK 17+). No Android SDK for labs.

## Explanation (hardcore depth)

OkHttp/Ktor are implementations. Domain code talks to an HttpClient interface.
Fakes stub method+path → response. Map status codes to sealed ApiError once at the
boundary so ViewModels never switch on raw ints.

## Common Mistakes

- Asserting on OkHttp internals in unit tests.
- Leaking HTTP status codes into UI layers.
- Treating all non-2xx the same.

## Extra Credit / Hard Mode

1. Delete every function body in this module's labs. Re-implement **blind** after 48 hours.
2. Break one invariant on purpose; restore it with a failing-then-passing self-test.
3. Explain the module's production failure mode to a rubber duck.

## Checkpoint (answer aloud)

1. What is the stub key for a fake response?
2. 404 maps to which domain error?
3. Where should retries live relative to the client?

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

- `06-01` — HttpClient + fake
- `06-02` — Error mapping

```bash
./scripts/run-lab.sh 06-01
```

## Standards

**PRIMARY:** [Android CDD](https://source.android.com/docs/compatibility/cdd) + [Play policies](https://play.google.com/about/developer-content-policy/) + Jetpack guidelines.
Track catalog: [REFERENCES.md](../REFERENCES.md).
