# 10 — Cucumber JSON report

## Mental model

Sketch JSON report shape for CI.

## Diagram

```text
results → json sketch
```

## Labs

- `10-01` / `10-02` — filled LTHW references

```bash
./scripts/run-lab.sh 10-01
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

- **PRIMARY:** Cucumber JSON formatter
- See also track [REFERENCES.md](../REFERENCES.md)
