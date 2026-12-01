# 09 — Reputation / ban score

## Mental model

Decay scores and hard-ban thresholds.

## Diagram

```text
events → score → ban gate
```

## Labs

- `09-01` / `09-02` — filled LTHW references

```bash
./scripts/run-lab.sh 09-01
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

- **PRIMARY:** peer reputation practice
- See also track [REFERENCES.md](../REFERENCES.md)
