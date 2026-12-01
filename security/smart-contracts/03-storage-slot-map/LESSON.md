> **FIDELITY:** Teaching sketch / host façade — synthetic fixtures; **not** wire-compatible with production chains, browsers, or mainnet.

# 03 — Storage slot map

## Mental model

State vars occupy slots; mapping slot derivation sketch.

## Diagram

```text
slot → value
```

## Labs

- `03-01` / `03-02` — filled LTHW references

```bash
./scripts/run-lab.sh 03-01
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

- **PRIMARY:** Solidity storage layout
- See also track [REFERENCES.md](../REFERENCES.md)
