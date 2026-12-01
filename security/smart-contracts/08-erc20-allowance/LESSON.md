# 08 — ERC-20 allowance

## Mental model

transferFrom spends allowance; approve sets allowance.

## Diagram

```text
allowance ≥ amount
```

## Labs

- `08-01` / `08-02` — filled LTHW references

```bash
./scripts/run-lab.sh 08-01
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

- **PRIMARY:** EIP-20
- See also track [REFERENCES.md](../REFERENCES.md)
