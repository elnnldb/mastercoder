> **FIDELITY:** Teaching sketch / host façade — synthetic fixtures; **not** wire-compatible with production stacks.

# 08 — Named pipe ACL

## Mental model

Pipe name allowlist.

## Diagram

```text
pipe policy
```

## Labs

- `08-01` / `08-02` — filled LTHW references

```bash
./scripts/run-lab.sh 08-01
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

- **PRIMARY:** named pipes
- See also track [REFERENCES.md](../REFERENCES.md)
