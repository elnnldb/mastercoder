# 09 — Undefined Behavior

UB means the abstract machine gives no requirements — compilers may delete checks,
miscompile, or worse. Experts program in the defined subset.

## Mental model

```
defined behavior  →  portable guarantees
unspecified       →  one of several OK outcomes
implementation-defined → documented by the implementation
undefined         →  anything (nasal demons)
```

## Common landmines

- Signed integer overflow
- Out-of-bounds access / use-after-free
- Strict aliasing violations
- Shift by ≥ width / negative shift
- Data races


## Diagram

```text
defined behavior ←── C abstract machine ──▶ UB
                         │
              signed overflow · dangling · OOB
  compilers may delete / reorder "impossible" paths
```

## Labs

- `09-01` — Safe arithmetic
- `09-02` — Strict-aliasing-safe type punning

## Checkpoint

1. Why is `(int)((unsigned)a + (unsigned)b)` sometimes preferred?
2. Is type-punning via union portable in C11?
3. Why might `-O2` "break" code that worked at `-O0`?

## Standards

**PRIMARY:** ISO/IEC 9899 (C11/C17) + [POSIX.1-2017](https://pubs.opengroup.org/onlinepubs/9699919799/) for systems APIs.
Track catalog: [REFERENCES.md](../REFERENCES.md).
