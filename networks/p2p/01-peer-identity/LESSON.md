# 01 — Peer identity / node id

## Mental model

Stable node ids anchor routing and reputation.

## Diagram

```text
node-id → verify → admit
```

## Labs

- `01-01` / `01-02` — filled LTHW references

```bash
./scripts/run-lab.sh 01-01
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

- **PRIMARY:** libp2p peer id; multihash practice
- See also track [REFERENCES.md](../REFERENCES.md)
