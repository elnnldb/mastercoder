# 00 — P2P mindset

## Mental model

No coordinator — partial membership and partition tolerance.

## Diagram

```text
peer mesh ↔ gossip ↔ storage
```

## Labs

- `00-01` / `00-02` — filled LTHW references

```bash
./scripts/run-lab.sh 00-01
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

- **PRIMARY:** libp2p overview; BEP 3
- See also track [REFERENCES.md](../REFERENCES.md)
