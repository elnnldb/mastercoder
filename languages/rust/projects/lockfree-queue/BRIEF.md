# lockfree-queue

## Goal

Bounded or unbounded MPSC queue built with atomics; stress-tested.

## Layout

```
projects/lockfree-queue/
  Cargo.toml
  src/lib.rs
  src/queue.rs
  tests/stress.rs
```

## Acceptance

- [ ] `push` / `pop` from multiple producers, one consumer (or document MPMC limits)
- [ ] No data races under `cargo test` (and ideally `miri` for a subset)
- [ ] Clear safety comments on every `unsafe` block
- [ ] Benchmark or stress test with N threads × M ops

## Non-goals

Crossbeam feature-parity; wait-free claims without proof.

## Depends

Modules 08 (atomics), 10 (unsafe soundness).
