**No live Docker daemon required. No privilege-escalation or escape kits.**

# 07 — Volume / bind mount policy

## Mental model

Bind mounts need absolute host paths; RO is the safe default for secrets.

## Diagram

```text
host path ──(ro|rw)──► container path
  deny: relative host, empty dst
```

## Labs

- `07-01` / `07-02` — filled LTHW references

```bash
./scripts/run-lab.sh 07-01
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

- **PRIMARY:** Docker bind mounts; volume drivers
- See also track [REFERENCES.md](../REFERENCES.md)
