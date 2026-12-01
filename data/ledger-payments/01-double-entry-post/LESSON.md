# 01 — Double-entry post

## Mental model

A post is a set of lines that must balance atomically.

## Diagram

```text
  post(tx_id, lines[]) → ok iff sum(debit)==sum(credit)
```

## Labs

- `01-01` / `01-02` — filled LTHW references (green)

```bash
./scripts/run-lab.sh 01-01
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

- **PRIMARY:** Double-entry bookkeeping (industry)
- See also track [REFERENCES.md](../REFERENCES.md)
