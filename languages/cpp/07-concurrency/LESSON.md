# 07 — Concurrency (expert floor)

Shared mutable state needs synchronization — mutex RAII, CV predicates, careful atomics.

## Mental model

```
lock_guard → lock on construct, unlock on destroy
CV wait(lock, pred) → always recheck predicate (spurious wakeups)
atomic → flag/counter without mutex; start with seq_cst
```


## Diagram

```text
Thread/Task A ──┐
Thread/Task B ──┼──▶ shared state?
Thread/Task C ──┘         │
                    mutex / channel / atomic
  prefer message passing over shared mut
```

## Labs

- `07-01` — mutex + lock_guard
- `07-02` — condition_variable + atomics

```bash
make lab LAB=07-01
```

## Checkpoint

1. Why unlock on exception paths matters?
2. Why pass a predicate to `cv.wait`?
3. What goes wrong with inconsistent lock order across threads?

## Standards

**PRIMARY:** ISO/IEC 14882 (C++20) + [C++ Core Guidelines](https://isocpp.github.io/CppCoreGuidelines/CppCoreGuidelines).
Track catalog: [REFERENCES.md](../REFERENCES.md).
