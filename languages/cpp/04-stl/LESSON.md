# 04 — STL Containers & Algorithms (expert floor)

Prefer algorithms and iterators over hand-rolled index loops.

## Mental model

```
Container owns elements → iterators denote positions → algorithms consume ranges
erase-remove: remove shifts, erase shrinks
```


## Diagram

```text
Containers ──▶ Iterators ──▶ Algorithms
  vector/map/unordered_* · begin/end · sort/find
  complexity guarantees are part of the API
```

## Labs

- `04-01` — Containers + algorithms
- `04-02` — Minimal input iterator

```bash
make lab LAB=04-01
```

## Checkpoint

1. Why is `erase(remove(...), end)` two steps?
2. What three operations make a minimal input iterator?
3. When is `unordered_map` the wrong default vs `map`?

## Standards

**PRIMARY:** ISO/IEC 14882 (C++20) + [C++ Core Guidelines](https://isocpp.github.io/CppCoreGuidelines/CppCoreGuidelines).
Track catalog: [REFERENCES.md](../REFERENCES.md).
