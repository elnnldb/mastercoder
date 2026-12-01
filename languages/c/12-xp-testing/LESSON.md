# 12 — XP & Testing

Red → green → refactor. Prefer table-driven tests. YAGNI until the second use.


## Diagram

```text
Red → Green → Refactor
  ┌──────┐   ┌──────┐   ┌─────────┐
  │ fail │ → │ pass │ → │ clean   │
  └──────┘   └──────┘   └─────────┘
  Unit ──▶ Integration ──▶ E2E (pyramid)
```

## Labs

- `12-01` — TDD fizzbuzz (complete reference)
- `12-02` — Table-driven tests

## Checkpoint

1. What do you delete when a test forces unwanted API surface?
2. Why is one assert-per-case table better than a wall of asserts?
3. When is a property test worth it in C?

## Production depth

Ship this module only when invariants are explicit, failure modes are named, and tests reject hostile/partial input. Prefer fail-closed behavior, bounded buffers, and measurable gates (asserts, goldens, caps) over “works on happy path.”

## Standards

**PRIMARY:** ISO/IEC 9899 (C11/C17) + [POSIX.1-2017](https://pubs.opengroup.org/onlinepubs/9699919799/) for systems APIs.
Track catalog: [REFERENCES.md](../REFERENCES.md).
