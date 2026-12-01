# 02 — Handshake

## Mental model

Version/capability exchange before data plane.

## Diagram

```text
HELLO → ACK → READY
```

## Labs

- `02-01` / `02-02` — filled LTHW references

```bash
./scripts/run-lab.sh 02-01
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

- **PRIMARY:** Noise IK pattern (conceptual)
- See also track [REFERENCES.md](../REFERENCES.md)
