# 11 — Design Patterns in C

Patterns that earn their keep: **opaque handles**, **vtable objects**, builders
as staged init. Skip pattern theater.


## Diagram

```text
Intent → choose pattern → structure → tradeoffs
  Creational: Factory / Builder / Singleton*
  Structural: Adapter / Decorator / Facade
  Behavioral: Strategy / Observer / Command
  (*prefer DI over global singleton)
```

## Labs

- `11-01` — Opaque handle
- `11-02` — Vtable strategy object

## Checkpoint

1. Why allocate the real struct only in the `.c` file?
2. What belongs in the vtable vs in the instance struct?
3. When is a vtable YAGNI vs a single function pointer?

## Production depth

Ship this module only when invariants are explicit, failure modes are named, and tests reject hostile/partial input. Prefer fail-closed behavior, bounded buffers, and measurable gates (asserts, goldens, caps) over “works on happy path.”

## Standards

**PRIMARY:** ISO/IEC 9899 (C11/C17) + [POSIX.1-2017](https://pubs.opengroup.org/onlinepubs/9699919799/) for systems APIs.
Track catalog: [REFERENCES.md](../REFERENCES.md).
