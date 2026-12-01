# 12 — XP & Testing (expert floor)

Red-green-refactor. Characterization tests lock legacy before you touch it.

## Mental model

```
failing test → minimal impl → refactor while green
legacy_total stays as oracle while total_price is cleaned
```


## Diagram

```text
Red → Green → Refactor
  ┌──────┐   ┌──────┐   ┌─────────┐
  │ fail │ → │ pass │ → │ clean   │
  └──────┘   └──────┘   └─────────┘
  Unit ──▶ Integration ──▶ E2E (pyramid)
```

## Labs

- `12-01` — TDD fizzbuzz
- `12-02` — Refactor legacy under tests

```bash
make lab LAB=12-01
```

## Checkpoint

1. What is the smallest fizzbuzz step after “1 → 1”?
2. Why keep `legacy_total` during a refactor?
3. When is a test over-specifying implementation?

## Standards

**PRIMARY:** ISO/IEC 14882 (C++20) + [C++ Core Guidelines](https://isocpp.github.io/CppCoreGuidelines/CppCoreGuidelines).
Track catalog: [REFERENCES.md](../REFERENCES.md).
