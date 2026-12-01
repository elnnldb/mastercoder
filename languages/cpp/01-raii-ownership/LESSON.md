# 01 — RAII & Ownership (expert floor)

If every resource is not tied to a destructor, you will leak under exceptions.

## Mental model

```
Acquire in ctor → use → release in dtor
Scope exit (return / throw / fallthrough) always runs dtors for fully constructed objects
```

## Rules that matter

1. **RAII** = resource lifetime ≡ object lifetime.
2. Delete copy for unique ownership until you implement move (Rule of Five later).
3. **ScopeGuard** patterns encode “do this on the way out” without `goto cleanup`.
4. Naked `new`/`fopen` without an owner is a bug waiting for an early return.


## Diagram

```text
{  Resource r;  // acquire in ctor
   use(r);
}  // release in dtor — even on exception
  ownership = who destroys · RAII = scope owns lifetime
```

## Labs

- `01-01` — ScopeGuard RAII
- `01-02` — Owning buffer with destructor

```bash
make lab LAB=01-01
```

## Checkpoint

1. Does a thrown exception skip `ScopeGuard` cleanup? Why/why not?
2. Why delete copy on an owning buffer?
3. What happens if move forgets to null the source pointer?

## Standards

**PRIMARY:** ISO/IEC 14882 (C++20) + [C++ Core Guidelines](https://isocpp.github.io/CppCoreGuidelines/CppCoreGuidelines).
Track catalog: [REFERENCES.md](../REFERENCES.md).
