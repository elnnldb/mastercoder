# 06 — Isolates & Concurrency (expert floor)

Isolates do not share mutable memory. Messages are copies (or transferables). This is the concurrency model.

## Mental model

```
Isolate.run → one-shot compute
SendPort/ReceivePort → ongoing channels
pool → bound concurrency for CPU work
```

## Do This

1. Read `lab_06_01` … `lab_06_04` headers (WHY / WORKED EXAMPLE).
2. Run `./scripts/run-lab.sh 06-01` then `06-02`, `06-03`, `06-04` — expect green.
3. Trace the echo handshake: who sends the first SendPort?
4. HARD MODE: wipe bodies; rebuild blind until green.

## What You Should See

```
Running 06-isolates :: lab_06_01_isolate_run_test.dart
All tests passed!
```

`06-01`: sum 1..100 matches. `06-02`: ping echoes. `06-03`: `[10,20,30,40]`. `06-04`: round-trip bytes; `Object()` not sendable.

## Explanation (hardcore depth)

**Isolate.run (06-01):** Spawns a short-lived isolate, runs a computation that
captures only sendable state, returns the result. Ideal for CPU bursts. Closures
that capture non-sendable objects (UI bindings, sockets) fail at spawn time.

**Ports (06-02):** Handshake pattern: main opens `ReceivePort`, spawns worker with
`main.sendPort`, worker creates its inbox and sends *its* `SendPort` first. Then
both sides exchange messages. Always have a shutdown token (`'stop'`) and close
ports — orphaned ports pin isolates.

**Pool (06-03):** Cap concurrent `Isolate.run` calls; write results by index so
completion order ≠ result order. This is the skeleton of production isolate pools.

**Transferables (06-04):** Default messages are deep-copied. `TransferableTypedData`
moves buffer ownership. Sendable set ≈ primitives, typed data, lists/maps of
sendables — not arbitrary object identity or most closures.

## Common Mistakes

- Sending a callback / BuildContext / open socket across isolates.
- Forgetting the handshake SendPort and treating the first payload as data.
- Unbounded parallel `Isolate.run` (spawn storm).
- Double-`materialize` on TransferableTypedData.
- Assuming shared mutable memory like threads in other languages.

## Extra Credit / Hard Mode

- Add request IDs to the echo protocol so out-of-order replies demux correctly.
- Bound the pool with a work queue + idle worker reuse (true pool, not N runs).
- 48h wipe: rebuild all four labs from signatures + tests only.

## Checkpoint (answer aloud)

1. Why can't you send a callback to another isolate?
2. When is a worker pool better than N× `Isolate.run`?
3. Copy vs transfer — when does TransferableTypedData win?


## Diagram

```text
Isolate A          Isolate B
  heap A   ←msg→    heap B
  no shared memory · SendPort / ReceivePort
```

## Labs

- `06-01` — Isolate.run
- `06-02` — SendPort / ReceivePort
- `06-03` — Worker pool sketch
- `06-04` — Transferables / shared awareness

```bash
./scripts/run-lab.sh 06-01
```

## Standards

**PRIMARY:** [Dart language specification](https://spec.dart.dev/DartLangSpecDraft.pdf) + [Effective Dart](https://dart.dev/effective-dart).
Track catalog: [REFERENCES.md](../REFERENCES.md).
