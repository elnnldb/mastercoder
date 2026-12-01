# 12 — Audit hash chain

## Mental model

Hash-chained audit events detect tampering.

## Diagram

```text
prev_hash → entry
```

## Labs

- `12-01` / `12-02` — filled LTHW references (green)

```bash
./scripts/run-lab.sh 12-01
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

- **PRIMARY:** Audit logging integrity
- See also track [REFERENCES.md](../REFERENCES.md)
