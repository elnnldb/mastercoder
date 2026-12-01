# 09 — Async Rust

`async` is **state machines + cooperative scheduling**, not threads.

## Mental model

```
async fn → impl Future
poll(cx) → Pending (registers Waker) | Ready(output)
Pin: self-referential futures must not move
```

## Cancellation

Dropping a future **cancels** it at the next `.await` boundary. Hold guards / IO with cancel-safe patterns; flush side effects carefully.

## Expert bar

- Write a manual `Future` once.
- Explain why `Pin` exists.
- Bound concurrency (semaphores / pools) — unbounded `spawn` is a prod incident.


## Diagram

```text
async fn → Future (state machine)
  .await yields to executor
  runtime: tokio/async-std · Pin
```

## Labs

- `09-01` manual Future
- `09-02` Pin
- `09-03` cancellation race
- `09-04` concurrency pool

## Checkpoint

1. What happens to a future dropped mid-await?
2. Why is `select!` cancel-unsafe for some operations?

## Standards

**PRIMARY:** [The Rust Reference](https://doc.rust-lang.org/reference/).
Track catalog: [REFERENCES.md](../REFERENCES.md).
