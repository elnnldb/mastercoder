# 12 — XP bisect harness

XP bisect harness.

## Diagram

```text
  failure symptom
       │
       ▼
  reproduce + capture (log / core / bt)
       │
       ▼
  narrow → fix → regression check
```

## Labs

- `12-01` — Bisect sim
- `12-02` — Predicate harness

```bash
make lab ID=12-01
```

## Checkpoint

1. Bisect invariant?
2. Predicate table?

## Production depth

Ship this module only when invariants are explicit, failure modes are named, and tests reject hostile/partial input. Prefer fail-closed behavior, bounded buffers, and measurable gates (asserts, goldens, caps) over “works on happy path.”

## Standards

- **PRIMARY:** Industry practice (bisect harnesses)
- See also track [REFERENCES.md](../REFERENCES.md)
