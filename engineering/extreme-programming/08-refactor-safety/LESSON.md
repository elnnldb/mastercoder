# 08 — Refactor safety

## Mental model

Tests green before and after refactor.

## Diagram

```text
tests → refactor gate
```

## Labs

- `08-01` / `08-02` — filled LTHW references

```bash
./scripts/run-lab.sh 08-01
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

- **PRIMARY:** refactoring
- See also track [REFERENCES.md](../REFERENCES.md)
