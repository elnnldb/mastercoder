> **FIDELITY:** Teaching sketch / host façade — synthetic fixtures; **not** wire-compatible with production stacks.

# 06 — Fault inject partition

## Mental model

Partition drops % of calls.

## Diagram

```text
drop_rate
```

## Labs

- `06-01` / `06-02` — filled LTHW references

```bash
./scripts/run-lab.sh 06-01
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

- **PRIMARY:** Chaos networking faults
- See also track [REFERENCES.md](../REFERENCES.md)
