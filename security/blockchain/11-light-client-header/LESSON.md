> **FIDELITY:** Teaching sketch / host façade — synthetic fixtures; **not** wire-compatible with production chains, browsers, or mainnet.

# 11 — Light client header

## Mental model

Verify header links prev + work/stake field present.

## Diagram

```text
header chain
```

## Labs

- `11-01` / `11-02` — filled LTHW references

```bash
./scripts/run-lab.sh 11-01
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

- **PRIMARY:** Light client concepts
- See also track [REFERENCES.md](../REFERENCES.md)
