# 06 — Exceptions & Error Handling (expert floor)

Know your guarantee: basic (no leak) vs strong (commit-or-rollback).

## Mental model

```
throw → stack unwind → dtors run (RAII critical)
strong: build side state, commit with noexcept swap
boundary: Result/expected for recoverable parse/domain errors
```


## Diagram

```text
throw ──▶ unwind stack (dtors run) ──▶ catch
  RAII keeps cleanup correct
  noexcept · exception safety levels (basic/strong)
```

## Labs

- `06-01` — Basic / strong exception safety
- `06-02` — Result / expected error style

```bash
make lab LAB=06-01
```

## Checkpoint

1. Why copy-then-swap gives a strong guarantee?
2. When prefer `Result` over exceptions?
3. What must never throw from a destructor used for cleanup?

## Standards

**PRIMARY:** ISO/IEC 14882 (C++20) + [C++ Core Guidelines](https://isocpp.github.io/CppCoreGuidelines/CppCoreGuidelines).
Track catalog: [REFERENCES.md](../REFERENCES.md).
