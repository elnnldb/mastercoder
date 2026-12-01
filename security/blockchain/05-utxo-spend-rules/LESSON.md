# 05 — UTXO spend rules

## Mental model

Inputs must exist, be unspent, amounts conserved (+fee).

## Diagram

```text
utxo set → spend
```

## Labs

- `05-01` / `05-02` — filled LTHW references

```bash
./scripts/run-lab.sh 05-01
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

- **PRIMARY:** Bitcoin UTXO model
- See also track [REFERENCES.md](../REFERENCES.md)
