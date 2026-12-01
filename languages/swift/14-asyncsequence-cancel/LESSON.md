# 14 — AsyncSequence Cancel & Backpressure

Cancellation is cooperative. Async sequences must **stop producing** when the
consumer cancels, and respect **backpressure** (do not flood unbounded buffers).

## Mental model

```
parent Task.cancel() → children see Task.isCancelled / CancellationError
AsyncSequence next() pulls → producer waits until pull (backpressure)
```


## Diagram

```text
AsyncSequence ──▶ for await
  cancellation ──▶ throws CancellationError
  backpressure via await pacing
```

## Labs

- `Lab1401CancelTree` — Cancel parent cancels child work
- `Lab1402Backpressure` — Bounded async sequence (pull-driven)

## Do This

1. Read this lesson.
2. `make lab 14` or `swift test --filter 14`
3. Study implementations; wipe bodies; reimplement blind.

## Checkpoint

1. What does “cooperative cancel” mean in a TaskGroup?
2. How does pull-driven iteration create backpressure?

## Standards

**PRIMARY:** [The Swift Programming Language](https://docs.swift.org/swift-book/documentation/the-swift-programming-language/) + [Swift Evolution](https://github.com/apple/swift-evolution).
Track catalog: [REFERENCES.md](../REFERENCES.md).
