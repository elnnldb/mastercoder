**No rug-pull kits, no mixer how-tos, no mainnet key handling, no chain attacks.**

# 00 — Blockchain mindset

## Mental model

Append-only chain of hashed blocks + consensus on tip. Host façades only — no mainnet keys.

## Diagram

```text
tx → block → hash(prev) → chain
```

## Labs

- `00-01` / `00-02` — filled LTHW references

```bash
./scripts/run-lab.sh 00-01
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

- **PRIMARY:** Bitcoin/Ethereum conceptual models; NIST hash
- See also track [REFERENCES.md](../REFERENCES.md)
