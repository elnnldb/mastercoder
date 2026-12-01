> **FIDELITY:** Teaching sketch / host façade — synthetic fixtures; **not** wire-compatible with production chains, browsers, or mainnet.

# 07 — Tx signature gate

## Mental model

Tx accepted only if signature verifies for from-address (façade).

## Diagram

```text
sig verify → accept
```

## Labs

- `07-01` / `07-02` — filled LTHW references

```bash
./scripts/run-lab.sh 07-01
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

- **PRIMARY:** ECDSA/secp256k1 correct-use (ring elsewhere)
- See also track [REFERENCES.md](../REFERENCES.md)
