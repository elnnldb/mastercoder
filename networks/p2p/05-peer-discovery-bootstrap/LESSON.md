# 05 — Bootstrap discovery

## Mental model

Seed lists must be bounded and validated.

## Diagram

```text
bootstrap list → dial policy
```

## Labs

- `05-01` / `05-02` — filled LTHW references

```bash
./scripts/run-lab.sh 05-01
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

- **PRIMARY:** BitTorrent tracker/DHT bootstrap
- See also track [REFERENCES.md](../REFERENCES.md)
