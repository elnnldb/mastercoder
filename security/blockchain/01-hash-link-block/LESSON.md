# 01 — Hash-linked blocks

## Mental model

block_hash = H(header); header includes prev_hash.

## Diagram

```text
prev → header → hash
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

- **PRIMARY:** Cryptographic hash chaining
- See also track [REFERENCES.md](../REFERENCES.md)
