# 07 — Piece bitfield

## Mental model

Bitfields summarize piece possession.

## Diagram

```text
bitfield bytes → have/missing
```

## Labs

- `07-01` / `07-02` — filled LTHW references

```bash
./scripts/run-lab.sh 07-01
```

## Common Mistakes

Happy-path stubs; unbounded inputs; treating façades as live systems.

## Checkpoint

1. Core invariant?
2. Fail-closed path?
3. Link to next module?
4. Production gate?

## Production depth

Named failure modes, caps, and assert/golden gates before ship.

## Standards

- **PRIMARY:** BEP 3 bitfield
- See also track [REFERENCES.md](../REFERENCES.md)
