# 03 — Scenario outline examples

## Mental model

Examples table expands outlines safely.

## Diagram

```text
Examples rows → cases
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

- **PRIMARY:** Scenario Outline
- See also track [REFERENCES.md](../REFERENCES.md)
