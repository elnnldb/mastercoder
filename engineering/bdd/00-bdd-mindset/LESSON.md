# 00 — BDD mindset

## Mental model

Given/When/Then expresses behavior, not implementation.

## Diagram

```text
Given → When → Then
```

## Labs

- `00-01` / `00-02` — filled LTHW references

```bash
./scripts/run-lab.sh 00-01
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

- **PRIMARY:** Cucumber BDD
- See also track [REFERENCES.md](../REFERENCES.md)
