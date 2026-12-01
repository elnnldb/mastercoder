# 15 — Production Issues (expert floor)

Production hardcore: cancel, partial failure, retry budgets, offload heuristics.

## Mental model

```
cancel → cooperative + cleanup in finally
batch → per-item outcomes
retry → budget + jitter + cap
isolate → offload when CPU ≫ spawn cost
```

## Do This

1. Read this lesson end-to-end; say the mental model aloud.
2. Open each lab (`15-01` … `15-04`) — study WHY / WORKED EXAMPLE / impl comments.
3. From `languages/dart` root: `./scripts/run-lab.sh 15-01` (then `15-02` … `15-04`) — expect **green**.
4. Trace cancel → `finally`, settle vs `Future.wait`, backoff math, threshold offload on paper.
5. **HARD MODE:** wipe function bodies (keep signatures + tests); re-implement blind until green.
6. Wait 48h; redo the hardest lab without looking.

## What You Should See

- Reference run: all four labs green with filled implementations.
- After wipe + rebuild: same green — you earned it.
- Cancel path sets `cleaned`; batch returns `ItemFail` mid-list; exhausted retry rethrows; large `n` offloads but matches `sumLocal`.

## Explanation (hardcore depth)

Timeout without a cancel flag is a lie — work keeps running. Production cancel is **cooperative**: poll `isCancelled`, always clean in `finally`, then throw a typed cancel error so callers do not treat it as success.

Batches that use all-or-nothing APIs invent whole-job outcomes. `settleAll` returns per-item `ItemOk` / `ItemFail` so operators retry only failures. Retry without a **budget** and **jitter** stampedes vendors; delay ≈ `min(cap, base * 2^attempt)` ± jitter. `Isolate.run` is not free — offload when measured CPU cost beats spawn cost (threshold heuristic), else stay local.

## Common Mistakes

- Cleaning only on the success path (leak on cancel).
- Catching the whole batch and returning “OK” with silent drops.
- Retry forever or with zero jitter under load.
- `Isolate.run` for tiny work (spawn tax > compute).

## Extra Credit / Hard Mode

- Wire cancel to a `StreamSubscription.cancel` and a wall-clock deadline.
- Add a retry classifier: retry network blips, never retry `FormatException`.
- Benchmark `sumMaybeIsolate` across thresholds; write the break-even `n` in TRACK.

## Checkpoint (answer aloud)

1. What leaks if you ignore cancel mid-job?
2. Why jitter on retry?
3. When is local CPU correct and isolate offload wrong?


## Diagram

```text
Symptom → measure → hypothesize → fix → verify
  ┌─────────┐   ┌──────┐   ┌───────┐
  │ latency │   │ CPU  │   │ leaks │
  │ errors  │──▶│ heap │──▶│ races │
  └─────────┘   └──────┘   └───────┘
  Reproduce locally · add guardrails · ship
```

## Labs

- `15-01` — Cancel without leaks
- `15-02` — Batch partial fail
- `15-03` — Retry + jitter + budget
- `15-04` — Isolate offload heuristic

```bash
./scripts/run-lab.sh 15-01
```

## Standards

**PRIMARY:** [Dart language specification](https://spec.dart.dev/DartLangSpecDraft.pdf) + [Effective Dart](https://dart.dev/effective-dart).
Track catalog: [REFERENCES.md](../REFERENCES.md).
