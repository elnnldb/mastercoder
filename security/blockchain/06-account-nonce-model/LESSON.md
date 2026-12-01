# 06 — Account nonce model

## Mental model

Account txs ordered by nonce; reject gaps/duplicates.

## Diagram

```text
nonce N → N+1
```

## Labs

- `06-01` / `06-02` — filled LTHW references

```bash
./scripts/run-lab.sh 06-01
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

- **PRIMARY:** Ethereum account model
- See also track [REFERENCES.md](../REFERENCES.md)
