**No live Docker daemon required. No privilege-escalation or escape kits.**

# 05 — Tag vs digest references

## Mental model

Tags move; digests pin. Production pulls prefer digest.

## Diagram

```text
name:tag  (mutable)
name@sha256:…  (immutable pin)
```

## Labs

- `05-01` / `05-02` — filled LTHW references

```bash
./scripts/run-lab.sh 05-01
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

- **PRIMARY:** OCI distribution; image reference grammar
- See also track [REFERENCES.md](../REFERENCES.md)
