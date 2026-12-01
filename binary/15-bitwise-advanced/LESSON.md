# 15 — Bitwise advanced

Branchless select, SWAR sketches, and denser flag/bitfield packing.

## Labs

- `15-01` — Branchless select + SWAR
- `15-02` — Dense flag / multi-field packing

```bash
make lab ID=15-01
```

## Checkpoint

1. How does `(mask & a) | (~mask & b)` select without a branch?
2. Why pack related flags into one word for atomics / wire formats?

## Standards

- **PRIMARY:** ISO/IEC 9899 (C bitwise); IEEE 754
- See also track [REFERENCES.md](../REFERENCES.md)
