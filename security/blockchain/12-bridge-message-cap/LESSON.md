> **FIDELITY:** Teaching sketch / host façade — synthetic fixtures; **not** wire-compatible with production chains, browsers, or mainnet.

# 12 — Bridge message cap

## Mental model

Cross-chain messages need size/rate caps (no bridge exploit kit).

## Diagram

```text
len ≤ max
```

## Labs

- `12-01` / `12-02` — filled LTHW references

```bash
./scripts/run-lab.sh 12-01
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

- **PRIMARY:** Bridge ops hardening
- See also track [REFERENCES.md](../REFERENCES.md)
