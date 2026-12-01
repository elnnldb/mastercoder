> **FIDELITY:** Teaching sketch / host façade — synthetic fixtures; **not** wire-compatible with production stacks.

# 09 — Convolution sketch

## Mental model

1D conv window.

## Diagram

```text
kernel
```

## Labs

- `09-01` / `09-02` — filled LTHW references

```bash
./scripts/run-lab.sh 09-01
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

- **PRIMARY:** CNN block
- See also track [REFERENCES.md](../REFERENCES.md)
