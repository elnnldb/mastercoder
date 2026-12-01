# 01 — Async & Event Loop

React concurrent features, fetch races, and “state update after unmount” all reduce to the event loop.

## The loop (simplified)

```
┌─ next macrotask (setTimeout, I/O, UI events)
│    run task
│    └─ drain ALL microtasks (promise then, queueMicrotask, MutationObserver)
└─ render / paint opportunities (browser)
```

**Rule:** after every macrotask, microtasks run to completion before the next macrotask or paint.

```js
console.log('A')
setTimeout(() => console.log('B'), 0)
Promise.resolve().then(() => console.log('C'))
console.log('D')
// A D C B
```

## Promises

- `then` callbacks are microtasks.
- `async/await` is syntax over promises — `await` yields to the microtask queue.
- Combinators: `all`, `allSettled`, `race`, `any` — know failure semantics of each.

## Cancellation

`AbortController` is the standard cancel signal. Wire it into `fetch`, timers you own, and async loops. Ignoring abort is how you get race conditions in React effects.

## Concurrency limits

Browsers and APIs hate unbounded `Promise.all` over 10k items. Build an async pool: N workers pulling from a queue.

## Lab focus

Predict ordering, implement abortable delay, write `asyncPool`, and implement `allSettled` (01-05) — the production cousin of `all` when partial failure must not kill the batch.


## Diagram

```text
call stack
     │
  microtasks (Promise)  ─┐
  macrotasks (timer/IO) ─┼─▶ event loop
                         │
  never block the loop; schedule work
```

## Standards

**PRIMARY:** [ECMA-262](https://tc39.es/ecma262/) (ECMAScript Language Specification).
Track catalog: [REFERENCES.md](../REFERENCES.md).
