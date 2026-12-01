# 02 — Chart of accounts

## Mental model

Accounts have codes and types (asset/liability/equity/revenue/expense).

## Diagram

```text
  code → Account{type, name}  lookup fail-closed
```

## Labs

- `02-01` / `02-02` — filled LTHW references (green)

```bash
./scripts/run-lab.sh 02-01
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

- **PRIMARY:** Chart of accounts practice
- See also track [REFERENCES.md](../REFERENCES.md)
