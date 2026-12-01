# 09 — Circuit under chaos

## Mental model

Open circuit when error ratio high.

## Diagram

```text
open/half/closed
```

## Labs

- `09-01` / `09-02` — filled LTHW references

```bash
./scripts/run-lab.sh 09-01
```

## Common Mistakes

Happy-path-only; unbounded inputs; treating façades as live systems.

## Checkpoint

1. Core invariant?
2. Fail-closed path?
3. Link to next module?
4. Production gate?

## Production depth

Named failure modes, caps, and assert/golden gates before ship.

## Standards

- **PRIMARY:** Circuit breaker
- See also track [REFERENCES.md](../REFERENCES.md)
