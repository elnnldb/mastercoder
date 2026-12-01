# 04 — Continuous integration gate

## Mental model

Main stays green before merge.

## Diagram

```text
checks → merge ok
```

## Labs

- `04-01` / `04-02` — filled LTHW references

```bash
./scripts/run-lab.sh 04-01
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

- **PRIMARY:** CI practice
- See also track [REFERENCES.md](../REFERENCES.md)
