> **FIDELITY:** Teaching sketch / host façade — synthetic fixtures; **not** wire-compatible with production stacks.

# 01 — Handle table sketch

## Mental model

Allocate/close opaque ids.

## Diagram

```text
handle table
```

## Labs

- `01-01` / `01-02` — filled LTHW references

```bash
./scripts/run-lab.sh 01-01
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

- **PRIMARY:** HANDLE model
- See also track [REFERENCES.md](../REFERENCES.md)
