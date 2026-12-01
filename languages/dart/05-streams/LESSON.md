# 05 — Streams (expert floor)

Streams are async sequences. Single-subscription vs broadcast is the first fork in the road.

## Mental model

```
single-subscription → one listener; pause/cancel matter for backpressure
broadcast → fan-out; late listeners miss prior events (unless you buffer)
```

## Do This

1. Read `lab_05_01` … `lab_05_04` headers (WHY / WORKED EXAMPLE).
2. Run `./scripts/run-lab.sh 05-01` then `05-02`, `05-03`, `05-04` — expect green.
3. Trace: what happens if a second listener attaches to `countTo` vs `asBroadcastCount`?
4. HARD MODE: wipe bodies; rebuild blind until green.

## What You Should See

```
Running 05-streams :: lab_05_01_single_broadcast_test.dart
All tests passed!
```

`05-01`: `[1,2,3]` and dual `[1,2]`. `05-02`: `[2,4]` / `n=3`. `05-03`: sync add visible immediately. `05-04`: `cancelCount==1`, pause still delivers all.

## Explanation (hardcore depth)

**Single vs broadcast (05-01):** A single-subscription stream is consumed once —
second `listen` throws. That matches HTTP bodies and file reads. Broadcast is a
fan-out bus: every *current* listener gets events; late joiners miss history unless
you buffer. `asBroadcastStream()` bridges a single producer to many consumers; the
upstream starts on the first listen.

**Transform (05-02):** `asyncMap` awaits each Future before requesting the next
event — natural backpressure, easy N+1 latency. `StreamTransformer` packages
reusable encode/decode steps you can `.transform` into pipelines.

**Controllers (05-03):** `StreamController` is the producer API. Respect
`isPaused` / `onPause` or you buffer unboundedly. `sync: true` delivers into the
caller's stack before `add` returns — great for tests, risky if listeners call
back into the sink.

**Cancel & pause (05-04):** Pause is temporary; cancel is teardown. Hook
`onCancel` to stop timers and close sockets. `pause` + delayed `resume` must not
drop events — the subscription buffers or the producer waits.

## Common Mistakes

- Calling `.asBroadcastStream()` and assuming late listeners get replay.
- Using `asyncMap` for parallel fan-out (it serializes — use explicit pools).
- Ignoring pause on a hot producer → OOM.
- Forgetting `onCancel` / `subscription.cancel()` in `dispose` / `finally`.
- `sync: true` controllers that re-enter `add` from a listener → stack overflow.

## Extra Credit / Hard Mode

- Buffer the last N events for late broadcast subscribers.
- Write a transformer that batches ints into lists of size K.
- 48h wipe: rebuild all four labs from signatures + tests only.

## Checkpoint (answer aloud)

1. Why does listening twice to a single-subscription stream throw?
2. What happens to events while a subscription is paused?
3. Does `timeout` on a stream cancel the upstream producer automatically?


## Diagram

```text
StreamController ──▶ Stream ──▶ listen / await for
  single-sub vs broadcast
  pause/resume · cancel · transform
```

## Labs

- `05-01` — Single vs broadcast
- `05-02` — transform / asyncMap
- `05-03` — StreamController backpressure
- `05-04` — Cancel & pause

```bash
./scripts/run-lab.sh 05-01
```

## Standards

**PRIMARY:** [Dart language specification](https://spec.dart.dev/DartLangSpecDraft.pdf) + [Effective Dart](https://dart.dev/effective-dart).
Track catalog: [REFERENCES.md](../REFERENCES.md).
