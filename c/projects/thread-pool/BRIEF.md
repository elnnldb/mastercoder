# thread-pool

## Goal

Fixed-size worker pool: enqueue jobs, workers pull, clean shutdown.

## Layout

```
projects/thread-pool/
  Makefile
  include/pool.h
  src/pool.c
  tests/test_pool.c
```

## Acceptance

- [ ] `pool_create(n)` / `pool_submit` / `pool_wait` / `pool_destroy`
- [ ] Mutex + condition variable; no lost wakeups
- [ ] Shutdown drains or rejects new work (document which)
- [ ] Test: N jobs increment a counter under a mutex

## Non-goals

Work stealing, priorities.

## Depends

Modules 08, 14.
