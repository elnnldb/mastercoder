# 07 — Threads & sync

## Mental model

```
Mutex exclusive; condvar wait/signal; atomics for lock-free counters.
```

## Rules that matter

1. Always unlock on all paths.
2. Condvar: wait in a while loop (spurious wakeups).
3. Memory order matters for atomics.

## Diagram

```text
  user request
       │
       ▼
  syscall
       │
       ▼
  kernel resource
```

## Labs

- `07-01` — Mutex counter
- `07-02` — Condvar queue

```bash
make lab ID=07-01
```

## Lab protocol

Complete worked examples with explanations — study, break, re-type blind.
See [LEARN_THE_HARD_WAY.md](../LEARN_THE_HARD_WAY.md).

## Checkpoint

1. Why while not if on wait?
2. PTHREAD_MUTEX_ERRORCHECK use?
3. Atomic RMW vs mutex?

## Standards

- **PRIMARY:** POSIX.1 pthreads; C11 atomics memory model
- See also track [REFERENCES.md](../REFERENCES.md)
