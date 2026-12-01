> **FIDELITY:** Teaching sketch / host façade — synthetic fixtures; **not** wire-compatible with production chains, browsers, or mainnet.

# 01 — ABI function selector

## Mental model

First 4 bytes of keccak(sig) select the function (façade: take provided selector).

## Diagram

```text
calldata[0..4] → selector
```

## Labs

- `01-01` / `01-02` — filled LTHW references

```bash
./scripts/run-lab.sh 01-01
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

- **PRIMARY:** Solidity ABI
- See also track [REFERENCES.md](../REFERENCES.md)
