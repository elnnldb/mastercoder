# 06 — NAT hole punch (policy)

## Mental model

Punch timing/policy only — no STUN exploit kits.

## Diagram

```text
NAT class → punch window
```

## Labs

- `06-01` / `06-02` — filled LTHW references

```bash
./scripts/run-lab.sh 06-01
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

- **PRIMARY:** RFC 4787; ICE policy (conceptual)
- See also track [REFERENCES.md](../REFERENCES.md)
