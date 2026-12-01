# 12 — Churn & membership

## Mental model

Heartbeats and stale peer eviction.

## Diagram

```text
heartbeat → stale evict
```

## Labs

- `12-01` / `12-02` — filled LTHW references

```bash
./scripts/run-lab.sh 12-01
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

- **PRIMARY:** SWIM; CRDT membership sketches
- See also track [REFERENCES.md](../REFERENCES.md)
