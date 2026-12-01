> **FIDELITY:** Teaching sketch / host façade — synthetic fixtures; **not** wire-compatible with production chains, browsers, or mainnet.

# 03 — PoW difficulty sketch

## Mental model

Valid hash must be under target; work = leading zeros sketch.

## Diagram

```text
H(header) < target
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

- **PRIMARY:** Bitcoin PoW concept
- See also track [REFERENCES.md](../REFERENCES.md)
