**NO exploit kits / reentrancy attack tutorials / mainnet drain playbooks. Defensive invariants only.**

# 00 — Smart contract mindset

## Mental model

Deterministic code + storage on-chain. Labs model EVM concepts in Rust — **no Solidity exploits**.

## Diagram

```text
tx calldata → EVM → storage/logs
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

- **PRIMARY:** Ethereum Yellow Paper concepts; Solidity docs
- See also track [REFERENCES.md](../REFERENCES.md)
