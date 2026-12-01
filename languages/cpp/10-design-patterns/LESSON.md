# 10 — Design Patterns (expert floor)

Patterns earn their keep on the second real use — not the first sketch.

## Mental model

```
Builder → many optional fields + validation at build()
Type erasure → one type, many callables (std::function shape)
```


## Diagram

```text
Intent → choose pattern → structure → tradeoffs
  Creational: Factory / Builder / Singleton*
  Structural: Adapter / Decorator / Facade
  Behavioral: Strategy / Observer / Command
  (*prefer DI over global singleton)
```

## Labs

- `10-01` — Fluent builder
- `10-02` — Type erasure / any-callable

```bash
make lab LAB=10-01
```

## Checkpoint

1. When is a builder better than telescoping constructors?
2. What heap cost does type erasure usually pay?
3. YAGNI: when do you refuse to add a pattern?

## Standards

**PRIMARY:** ISO/IEC 14882 (C++20) + [C++ Core Guidelines](https://isocpp.github.io/CppCoreGuidelines/CppCoreGuidelines).
Track catalog: [REFERENCES.md](../REFERENCES.md).
