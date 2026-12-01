**No live Docker daemon required. No privilege-escalation or escape kits.**

# 13 — Delivery Docker gate

## Mental model

Ship only when digest pin, non-root, no privileged, health defined.

## Diagram

```text
gates: digest ∧ nonroot ∧ !privileged ∧ healthcheck
```

## Labs

- `13-01` / `13-02` — filled LTHW references

```bash
./scripts/run-lab.sh 13-01
```

## Common Mistakes

Happy-path-only; treating façades as a live daemon; `:latest` in production; root+privileged by default.

## Checkpoint

1. Core invariant?
2. Fail-closed path?
3. Link to next module?
4. Production gate?

## Production depth

Named failure modes, caps, and assert/golden gates before ship.

## Standards

- **PRIMARY:** Container delivery readiness practice
- See also track [REFERENCES.md](../REFERENCES.md)
