> **FIDELITY:** Teaching sketch / host façade — synthetic fixtures; **not** wire-compatible with production stacks.

# 09 — FX conversion sketch

## Mental model

Convert minor units with explicit rate + rounding mode.

## Diagram

```text
amount × rate / scale
```

## Labs

- `09-01` / `09-02` — filled LTHW references (green)

```bash
./scripts/run-lab.sh 09-01
```

## Common Mistakes

Happy-path-only logic; unbounded input; confusing façade with live systems.

## Checkpoint

1. What invariant does this module teach?
2. What must fail closed?
3. How does it connect to the next module?
4. What production gate would you add?

## Production depth

Ship with named failure modes, caps/assert gates, and measurable signals — not demo-only paths.

## Standards

- **PRIMARY:** ISO 4217 minor units
- See also track [REFERENCES.md](../REFERENCES.md)
