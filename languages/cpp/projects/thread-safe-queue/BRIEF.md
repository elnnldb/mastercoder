# thread-safe-queue

## Goal

Bounded MPMC-style queue (or SPSC) using mutex + condition_variable.

## Layout

```
projects/thread-safe-queue/
  include/ts_queue.hpp
  tests/queue_test.cpp
  Makefile
```

## Acceptance

- [ ] `push` / `pop` thread-safe
- [ ] Bounded capacity; push waits or fails when full (document choice)
- [ ] Shutdown / close wakes waiters
- [ ] Multi-thread test: N producers, M consumers, checksum matches

## Non-goals

Lock-free queue, wait-free claims.

## Depends

Module 07.
