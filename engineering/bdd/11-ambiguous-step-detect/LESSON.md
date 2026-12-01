# 11 — Ambiguous step detect

## Mental model

Multiple pattern matches fail closed.

## Diagram

```text
patterns → unique match
```

## Labs

- `11-01` / `11-02` — filled LTHW references

```bash
./scripts/run-lab.sh 11-01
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

- **PRIMARY:** ambiguous glue guard
- See also track [REFERENCES.md](../REFERENCES.md)
