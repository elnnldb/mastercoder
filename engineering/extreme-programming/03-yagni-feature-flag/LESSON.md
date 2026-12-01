# 03 — YAGNI feature flag kill

## Mental model

Disabled flags block release paths.

## Diagram

```text
flag → allow ship
```

## Labs

- `03-01` / `03-02` — filled LTHW references

```bash
./scripts/run-lab.sh 03-01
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

- **PRIMARY:** YAGNI
- See also track [REFERENCES.md](../REFERENCES.md)
