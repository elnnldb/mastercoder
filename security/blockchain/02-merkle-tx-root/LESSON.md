> **FIDELITY:** Teaching sketch / host façade — synthetic fixtures; **not** wire-compatible with production chains, browsers, or mainnet.

# 02 — Merkle tx root

## Mental model

Binary Merkle root commits to ordered txs.

## Diagram

```text
leaves → parents → root
```

## Labs

- `02-01` / `02-02` — filled LTHW references

```bash
./scripts/run-lab.sh 02-01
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

- **PRIMARY:** Merkle trees (Bitcoin)
- See also track [REFERENCES.md](../REFERENCES.md)
