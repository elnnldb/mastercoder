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


## Diagram

```text
main ──▶ pthread_create ──▶ worker threads
              │
         mutex/cond/rwlock around shared data
  join/detach · avoid data races · memory order
```

## Labs

- `08-01` — Mutex counter
- `08-02` — Producer / consumer

Compile with `-pthread` (the Makefile/script adds it automatically).

## Checkpoint

1. Why is `++shared` without a mutex a bug even if it "usually works"?
2. What must you hold when calling `pthread_cond_wait`?
3. How do you avoid lost wakeups?

## Standards

**PRIMARY:** ISO/IEC 9899 (C11/C17) + [POSIX.1-2017](https://pubs.opengroup.org/onlinepubs/9699919799/) for systems APIs.
Track catalog: [REFERENCES.md](../REFERENCES.md).
