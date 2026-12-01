# 10 — Event log topics

## Mental model

Indexed topics + data length caps.

## Diagram

```text
topic0 = sig
```

## Labs

- `10-01` / `10-02` — filled LTHW references

```bash
./scripts/run-lab.sh 10-01
```

## Common Mistakes

Happy-path-only; unbounded input; treating façades as live mainnet/browser/CDN.

## Checkpoint

1. Core invariant?
2. Fail-closed path?
3. Link to next module?
4. Production gate?

## Production depth

Named failure modes, caps, and assert/golden gates before ship.

## Standards

- **PRIMARY:** Solidity events / logs
- See also track [REFERENCES.md](../REFERENCES.md)
