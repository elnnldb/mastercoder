# 08 — Pthreads

Shared mutable state needs synchronization. Mutexes protect critical sections;
condition variables coordinate wait/signal without busy loops.

## Mental model

```
threads share address space
data race = UB (in C11 terms: conflicting non-atomic access without sync)
mutex: exclusive region
condvar: wait for predicate under mutex
```

## Labs

- `08-01` — Mutex counter
- `08-02` — Producer / consumer

Compile with `-pthread` (the Makefile/script adds it automatically).

## Checkpoint

1. Why is `++shared` without a mutex a bug even if it "usually works"?
2. What must you hold when calling `pthread_cond_wait`?
3. How do you avoid lost wakeups?
