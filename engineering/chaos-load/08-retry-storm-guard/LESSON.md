# 08 — Retry storm guard

## Mental model

Retries × clients amplify; budget total attempts.

## Diagram

```text
max_attempts
```

## Labs

- `08-01` / `08-02` — filled LTHW references

```bash
./scripts/run-lab.sh 08-01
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

- **PRIMARY:** Resilience patterns
- See also track [REFERENCES.md](../REFERENCES.md)
