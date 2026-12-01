# 07 — Preprocessor

Macros are textual — hygiene (parentheses, `do { } while (0)`) prevents surprises.
X-macros keep enums/strings/tables in sync.


## Diagram

```text
source ──▶ #include / #define / #if ──▶ expanded TU
  macros: textual · include guards · #pragma once
  prefer inline/static inline over heavy macros
```

## Labs

- `07-01` — Macro hygiene
- `07-02` — X-macros

## Checkpoint

1. Why wrap multi-statement macros in `do { } while (0)`?
2. What does `#x` do in a macro?
3. When should you prefer an `inline` function over a macro?

## Production depth

Ship this module only when invariants are explicit, failure modes are named, and tests reject hostile/partial input. Prefer fail-closed behavior, bounded buffers, and measurable gates (asserts, goldens, caps) over “works on happy path.”

## Standards

**PRIMARY:** ISO/IEC 9899 (C11/C17) + [POSIX.1-2017](https://pubs.opengroup.org/onlinepubs/9699919799/) for systems APIs.
Track catalog: [REFERENCES.md](../REFERENCES.md).
