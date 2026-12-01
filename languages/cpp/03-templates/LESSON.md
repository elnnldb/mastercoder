# 03 — Templates (expert floor)

Templates monomorphize: each instantiation is its own concrete code.

## Mental model

```
template <typename T>  → compiler stamps out T=int, T=string, …
concept C             → constrain early with readable errors
specialization        → replace the primary for a specific T
```


## Diagram

```text
template<typename T> ──▶ instantiate per T
  overload resolution · SFINAE/concepts · constexpr
  header-visible definitions (usually)
```

## Labs

- `03-01` — Function & class templates
- `03-02` — Specialization / concepts

```bash
make lab LAB=03-01
```

## Checkpoint

1. Why can `Stack<int>` and `Stack<string>` have different codegen?
2. When is a full specialization clearer than `if constexpr`?
3. What does a concept buy you vs SFINAE?

## Standards

**PRIMARY:** ISO/IEC 14882 (C++20) + [C++ Core Guidelines](https://isocpp.github.io/CppCoreGuidelines/CppCoreGuidelines).
Track catalog: [REFERENCES.md](../REFERENCES.md).
