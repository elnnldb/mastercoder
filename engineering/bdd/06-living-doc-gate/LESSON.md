# 06 — Living doc gate

## Mental model

Executable specs must stay green for docs publish.

## Diagram

```text
spec green → publish
```

## Labs

- `06-01` / `06-02` — filled LTHW references

```bash
./scripts/run-lab.sh 06-01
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

- **PRIMARY:** living documentation
- See also track [REFERENCES.md](../REFERENCES.md)
