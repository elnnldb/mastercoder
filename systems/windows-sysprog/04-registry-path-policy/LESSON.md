> **FIDELITY:** Teaching sketch / host façade — synthetic fixtures; **not** wire-compatible with production stacks.

# 04 — Registry path policy

## Mental model

Prefix allowlist.

## Diagram

```text
HKLM allow
```

## Labs

- `04-01` / `04-02` — filled LTHW references

```bash
./scripts/run-lab.sh 04-01
```

## Common Mistakes

Happy-path-only; unbounded inputs; treating façades as live systems.

## Checkpoint

1. Core invariant?
2. Fail-closed path?
3. Link to next module?
4. Production gate?

## Production depth

Named failure modes, caps, and assert/golden gates before ship.

## Standards

- **PRIMARY:** registry hardening
- See also track [REFERENCES.md](../REFERENCES.md)
