# 13 — P2P delivery gate

## Mental model

Ship only with caps, auth, and anti-sybil checks.

## Diagram

```text
flags → ship gate
```

## Labs

- `13-01` / `13-02` — filled LTHW references

```bash
./scripts/run-lab.sh 13-01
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

- **PRIMARY:** P2P service readiness
- See also track [REFERENCES.md](../REFERENCES.md)
