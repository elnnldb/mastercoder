# 04 — Futures & Async (expert floor)

A `Future` is a single-shot async value. Zones are the hidden ambient context. Cancel is cooperative.

## Mental model

```
Future = memoized async result
Completer = producer-side Future
Zone = error handler + values ambient to async callbacks
```

## Do This

1. Implement combinators, Completer bridges, zone capture, and timeout/cancel drills.
2. Draw the timeline for `firstOf` with two delayed futures before coding.
3. Run:

```bash
./scripts/run-lab.sh 04-01
./scripts/run-lab.sh 04-02
./scripts/run-lab.sh 04-03
./scripts/run-lab.sh 04-04
```

4. After green: call `Future.timeout` on a long delay and print when the original work finishes — prove timeout ≠ cancel.

## What You Should See

- `sumAll` / `firstOf` / `successfulOnly` match the async tests.
- Callback → Completer → `'ok'`; `failAfter` surfaces `StateError`.
- Zone-captured microtask errors land in the returned list; zone values read as `'abc'`.
- Timeout returns fallback `-1`; cancel token throws `StateError('cancelled')`.

## Explanation (hardcore depth)

**Future** memoizes a single async result (value or error). `async`/`await` is sequential sugar over then-chains. **Combinators**: `Future.wait` fails fast unless you handle each future; `Future.any` races; partial-success APIs must `try/catch` per future (or equivalent) — never "forget" a future.

**Completer** is the producer side: you hold the Completer privately, return `completer.future`, and complete/completeError exactly once. Use it to bridge callback APIs. Do not leak Completer fields in public types.

**Zones** wrap the ambient async context: uncaught async errors hit the zone's handler (`runZonedGuarded`). Zone values carry request/trace IDs without threading them through every signature. Flutter and servers bind zones for crash reporting — tests must bind deliberately or errors escape to the harness.

**Timeout** (`Future.timeout`) fails *your await* with `TimeoutException`. It does **not** cancel the underlying work unless you design cooperative cancel (tokens, `CancelableOperation`, aborting IO). Production cancel is always cooperative: check a flag/token before side effects and throw a typed error.

## Common Mistakes

- `Future.wait` on a batch and treating one failure as "all or nothing" when the product needs partial success.
- Completing a Completer twice, or never completing it (hang).
- Assuming `timeout` stops the network call.
- Letting async errors escape outside `runZonedGuarded` in long-running isolates/servers.
- Returning Completer from public APIs instead of `Future`.

## Extra Credit / Hard Mode

1. Delete bodies; re-implement blind in 48h.
2. Add a real cancel that ignores late Completer completions after cancel.
3. Nest zones with different error handlers — predict which handler sees a microtask throw.

## Checkpoint (answer aloud)

Answer aloud:

1. Does `timeout` cancel the original Future's work?
2. What does `runZonedGuarded` buy you in production servers?
3. When should you use Completer vs just `async`/`await`?
4. Why must cancel be cooperative in Dart?


## Diagram

```text
Future<T>
  pending ──▶ complete(value) or completeError
await f;  ·  then / catchError / whenComplete
  microtask vs event queue
```

## Labs

- `04-01` — Future combinators
- `04-02` — Completer
- `04-03` — Zones
- `04-04` — Timeout / cancel patterns

```bash
./scripts/run-lab.sh 04-01
```

## Standards

**PRIMARY:** [Dart language specification](https://spec.dart.dev/DartLangSpecDraft.pdf) + [Effective Dart](https://dart.dev/effective-dart).
Track catalog: [REFERENCES.md](../REFERENCES.md).
