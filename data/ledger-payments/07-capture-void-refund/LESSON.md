# 07 — Capture void refund

## Mental model

Capture ≤ authorized; refund ≤ captured.

## Diagram

```text
caps on amounts
```

## Labs

- `07-01` / `07-02` — filled LTHW references (green)

```bash
./scripts/run-lab.sh 07-01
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

- **PRIMARY:** Card not present settlement practice
- See also track [REFERENCES.md](../REFERENCES.md)
