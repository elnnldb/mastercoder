# 04 — Backpressure & flow control

Hardcore floor: if you cannot teach these labs without scrolling, you do not own this topic yet.

Producers that outrun consumers fill topics until latency, OOM, or silent drop appears. Backpressure (bounded queues, credits) and a DLQ path keep overload observable instead of melting the broker path under “just retry forever.”

## Mental model

Study each lab header (**WHY** / **WORKED EXAMPLE** / **HARD MODE**). Predict behavior before you run.
All external systems (brokers, caches, vector stores, PLCs) are **in-process fakes** — the point is the mental model.

## Diagram

```text
  producer
     │  publish (credit / bounded buffer)
     ▼
  ┌───────┐
  │ topic │──► consumer ──► process OK ──► ack / commit
  └───┬───┘        │
      │            │ fail / poison / timeout
      │            ▼
      │         ┌─────┐
      │         │ DLQ │  (dead-letter; inspect, don't hot-loop)
      │         └─────┘
      │
      └── when full: drop-oldest / withhold credit  ◄── backpressure
```

## Labs

- `lab_04_01_bounded_queue_drop` — Bounded queue with drop-oldest
- `lab_04_02_credit_based_flow` — Credit-based flow control

## Do This

1. Read this lesson.
2. Run the reference labs green: `make lab XX` or `pytest XX-module/ -q`
3. Study implementations + comments line by line.
4. Wipe function/method bodies (keep signatures + tests).
5. Reimplement blind until green; explain aloud.
6. 48h later: HARD MODE redo.

## Common Mistakes

- Skimming green tests without reconstructing the design.
- Weakening tests to match a broken mental model.
- Treating the in-process fake as production Kafka/Redis/Modbus.

## Extra Credit / Hard Mode

Delete every lab body in this module. Rebuild from the test contracts only.

## Standards

- Primary: Reactive Streams / RFC 9113 (HTTP/2 flow control)
- Full map: [REFERENCES.md](../REFERENCES.md)
