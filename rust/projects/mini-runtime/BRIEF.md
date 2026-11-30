# mini-runtime

## Goal

Tiny async executor: `spawn`, `block_on`, waker-driven polling.

## Layout

```
projects/mini-runtime/
  Cargo.toml
  src/lib.rs
  src/task.rs
  src/waker.rs
  tests/smoke.rs
```

## Acceptance

- [ ] `block_on(fut)` drives a future to completion on the current thread
- [ ] `spawn` schedules a `'static` future; nested spawn works
- [ ] Custom `Waker` wakes a task that previously returned `Pending`
- [ ] Dropping the executor does not leak parked tasks (document behavior)
- [ ] Unit tests without tokio/async-std

## Non-goals

Multi-threaded work stealing, timers, IO reactor.

## Depends

Module 09 (Future / Pin / cancel).
