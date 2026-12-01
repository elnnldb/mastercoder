# 04 — Tags & hooks ordering

## Mental model

Before/After hooks respect tag filters.

## Diagram

```text
tags → hook order
```

## Labs

- `04-01` / `04-02` — filled LTHW references

```bash
./scripts/run-lab.sh 04-01
```

## Common Mistakes

Happy-path stubs; unbounded inputs; treating façades as live systems.

## Checkpoint

1. Core invariant?
2. Fail-closed path?
3. Link to next module?
4. Production gate?

## Production depth

Named failure modes, caps, and assert/golden gates before ship.

## Standards

- **PRIMARY:** Cucumber hooks
- See also track [REFERENCES.md](../REFERENCES.md)
