# 07 — Bulkhead

## Mental model

Isolate pools so one dependency cannot exhaust all threads.

## Diagram

```text
pool caps
```

## Labs

- `07-01` / `07-02` — filled LTHW references

```bash
./scripts/run-lab.sh 07-01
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

- **PRIMARY:** Bulkhead pattern
- See also track [REFERENCES.md](../REFERENCES.md)
