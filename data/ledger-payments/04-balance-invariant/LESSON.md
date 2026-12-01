# 04 — Balance invariant

## Mental model

Per-account balance = debits − credits for assets.

## Diagram

```text
account → balance
```

## Labs

- `04-01` / `04-02` — filled LTHW references (green)

```bash
./scripts/run-lab.sh 04-01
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

- **PRIMARY:** Double-entry
- See also track [REFERENCES.md](../REFERENCES.md)
