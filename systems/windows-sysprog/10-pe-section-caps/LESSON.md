> **FIDELITY:** Teaching sketch / host façade — synthetic fixtures; **not** wire-compatible with production stacks.

# 10 — PE section caps

## Mental model

Section size bomb caps.

## Diagram

```text
PE
```

## Labs

- `10-01` / `10-02` — filled LTHW references

```bash
./scripts/run-lab.sh 10-01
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

- **PRIMARY:** PE/COFF
- See also track [REFERENCES.md](../REFERENCES.md)
