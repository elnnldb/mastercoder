# 05 — Smart Pointers (expert floor)

Ownership belongs in types — `unique_ptr` exclusive, `shared_ptr` shared, `weak_ptr` observes.

## Mental model

```
unique_ptr  → one owner, move-only
shared_ptr  → refcounted; cycles leak
weak_ptr    → break cycles; lock() upgrades if alive
```


## Diagram

```text
unique_ptr<T> ── exclusive owner ──▶ delete
shared_ptr<T> ── refcount ──▶ delete at 0
weak_ptr<T>   ── observe without owning
  prefer unique_ptr; shared only for shared ownership
```

## Labs

- `05-01` — unique_ptr + custom deleter
- `05-02` — shared_ptr / weak_ptr cycles

```bash
make lab LAB=05-01
```

## Checkpoint

1. Why custom deleters for `FILE*` / pool slots?
2. How does parent↔child leak without `weak_ptr`?
3. When is `shared_ptr` a smell vs necessary?

## Standards

**PRIMARY:** ISO/IEC 14882 (C++20) + [C++ Core Guidelines](https://isocpp.github.io/CppCoreGuidelines/CppCoreGuidelines).
Track catalog: [REFERENCES.md](../REFERENCES.md).
