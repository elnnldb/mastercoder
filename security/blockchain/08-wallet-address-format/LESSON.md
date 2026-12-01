# 08 — Wallet address format

## Mental model

Hex address length/prefix gates (0x + 40 hex sketch).

## Diagram

```text
0x + 40 hex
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

- **PRIMARY:** Ethereum address practice
- See also track [REFERENCES.md](../REFERENCES.md)
