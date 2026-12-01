# 11 — Ranges & Functional Style (expert floor)

Compose transforms lazily; keep domain pure; push I/O to edges.

## Mental model

```
views::filter | views::transform → lazy pipeline
pure normalize(s) → deterministic, no I/O
edge load_and_normalize → may touch disk/network later
```


## Diagram

```text
view | filter | transform | take
  lazy pipeline · no intermediate containers
  ranges:: algorithms + views compose
```

## Labs

- `11-01` — Ranges / algorithm pipeline
- `11-02` — Pure transform + impure edge

```bash
make lab LAB=11-01
```

## Checkpoint

1. Why are ranges lazy useful for large inputs?
2. What makes a function “pure” enough to test without mocks?
3. Where should logging live relative to the pure core?

## Standards

**PRIMARY:** ISO/IEC 14882 (C++20) + [C++ Core Guidelines](https://isocpp.github.io/CppCoreGuidelines/CppCoreGuidelines).
Track catalog: [REFERENCES.md](../REFERENCES.md).
