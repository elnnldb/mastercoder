> **FIDELITY:** Teaching sketch / host façade — synthetic fixtures; **not** wire-compatible with production chains, browsers, or mainnet.

# 02 — Calldata decode sketch

## Mental model

Decode word-aligned args after selector; reject short calldata.

## Diagram

```text
selector | arg0 | arg1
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

- **PRIMARY:** Solidity ABI encoding
- See also track [REFERENCES.md](../REFERENCES.md)
