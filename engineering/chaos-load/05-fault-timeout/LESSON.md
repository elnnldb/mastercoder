> **FIDELITY:** Teaching sketch / host façade — synthetic fixtures; **not** wire-compatible with production stacks.

# 05 — Fault inject timeout

## Mental model

Inject dependency timeouts; callers must bound wait.

## Diagram

```text
timeout_ms budget
```

## Labs

- `05-01` / `05-02` — filled LTHW references

```bash
./scripts/run-lab.sh 05-01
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

- **PRIMARY:** Chaos fault catalog
- See also track [REFERENCES.md](../REFERENCES.md)
