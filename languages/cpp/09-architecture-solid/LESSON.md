# 09 — Architecture & SOLID in C++ (expert floor)

Depend on abstractions; keep interfaces narrow; extend via new types.

## Mental model

```
Policy → Port (abstract) → Adapter (concrete)
OCP: new Discount strategy, not another switch case
ISP: Reader vs Writer, not GodIO
```


## Diagram

```text
Client ──▶ Port/Interface
              │
     ┌────────┼────────┐
     ▼        ▼        ▼
  Impl A   Impl B   Mock
  (SRP: one reason to change; DIP: depend on abstractions)
```

## Labs

- `09-01` — SRP + DIP with abstract ports
- `09-02` — OCP strategy + ISP

```bash
make lab LAB=09-01
```

## Checkpoint

1. How does injecting `RateProvider` enable unit tests?
2. What breaks if `Discount` becomes a giant enum switch?
3. Why split Reader/Writer?

## Standards

**PRIMARY:** ISO/IEC 14882 (C++20) + [C++ Core Guidelines](https://isocpp.github.io/CppCoreGuidelines/CppCoreGuidelines).
Track catalog: [REFERENCES.md](../REFERENCES.md).
