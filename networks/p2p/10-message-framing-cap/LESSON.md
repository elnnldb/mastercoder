# 10 — Message framing length-cap

## Mental model

Length-prefixed frames reject oversize early.

## Diagram

```text
len u32 BE → payload cap
```

## Labs

- `10-01` / `10-02` — filled LTHW references

```bash
./scripts/run-lab.sh 10-01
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

- **PRIMARY:** length-prefix framing
- See also track [REFERENCES.md](../REFERENCES.md)
