# 03 — Templates (expert floor)

Templates monomorphize: each instantiation is its own concrete code.

## Mental model

```
template <typename T>  → compiler stamps out T=int, T=string, …
concept C             → constrain early with readable errors
specialization        → replace the primary for a specific T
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
