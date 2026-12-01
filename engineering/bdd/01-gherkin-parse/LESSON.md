# 01 — Gherkin parse sketch

## Mental model

Feature/Scenario/steps with caps.

## Diagram

```text
Feature file → AST sketch
```

## Labs

- `01-01` / `01-02` — filled LTHW references

```bash
./scripts/run-lab.sh 01-01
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

- **PRIMARY:** Gherkin grammar
- See also track [REFERENCES.md](../REFERENCES.md)
