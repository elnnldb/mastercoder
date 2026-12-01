# 10 — Reorg depth policy

## Mental model

Confirmations require depth ≥ N against reorg risk.

## Diagram

```text
depth ≥ N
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

- **PRIMARY:** Exchange deposit practice
- See also track [REFERENCES.md](../REFERENCES.md)
