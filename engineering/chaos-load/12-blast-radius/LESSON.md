# 12 — Blast radius

## Mental model

Chaos experiment scope must be allowlisted.

## Diagram

```text
scope allow
```

## Labs

- `12-01` / `12-02` — filled LTHW references

```bash
./scripts/run-lab.sh 12-01
```

## Common Mistakes

Happy-path-only; unbounded inputs; treating façades as live systems.

## Checkpoint

1. Core invariant?
2. Fail-closed path?
3. Link to next module?
4. Production gate?

## Production depth

Named failure modes, caps, and assert/golden gates before ship.

## Standards

- **PRIMARY:** Chaos engineering safety
- See also track [REFERENCES.md](../REFERENCES.md)
