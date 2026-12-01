# 02 — Virtual users

## Mental model

VUs open sessions; cap max VUs.

## Diagram

```text
vu_count ≤ max
```

## Labs

- `02-01` / `02-02` — filled LTHW references

```bash
./scripts/run-lab.sh 02-01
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

- **PRIMARY:** k6/JMeter vocabulary (industry)
- See also track [REFERENCES.md](../REFERENCES.md)
