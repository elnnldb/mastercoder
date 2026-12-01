# 05 — Failing assertion mapping

## Mental model

Map assertion failures to step lines.

## Diagram

```text
panic msg → step ref
```

## Labs

- `05-01` / `05-02` — filled LTHW references

```bash
./scripts/run-lab.sh 05-01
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

- **PRIMARY:** test reporting
- See also track [REFERENCES.md](../REFERENCES.md)
