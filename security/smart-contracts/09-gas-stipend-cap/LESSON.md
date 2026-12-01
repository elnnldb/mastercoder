> **FIDELITY:** Teaching sketch / host façade — synthetic fixtures; **not** wire-compatible with production chains, browsers, or mainnet.

# 09 — Gas stipend cap

## Mental model

External call gas capped; fail closed if required > remaining sketch.

## Diagram

```text
gas ≤ stipend
```

## Labs

- `09-01` / `09-02` — filled LTHW references

```bash
./scripts/run-lab.sh 09-01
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

- **PRIMARY:** EVM CALL gas
- See also track [REFERENCES.md](../REFERENCES.md)
