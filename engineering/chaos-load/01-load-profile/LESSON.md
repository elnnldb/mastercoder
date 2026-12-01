# 01 — Load profile

## Mental model

RPS + concurrency + think time define a profile.

## Diagram

```text
profile → schedule
```

## Labs

- `01-01` / `01-02` — filled LTHW references

```bash
./scripts/run-lab.sh 01-01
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

- **PRIMARY:** Load testing practice
- See also track [REFERENCES.md](../REFERENCES.md)
