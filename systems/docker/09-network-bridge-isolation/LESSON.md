**No live Docker daemon required. No privilege-escalation or escape kits.**

# 09 — Bridge network isolation

## Mental model

Default bridge is shared; user-defined bridges get DNS + isolation.

## Diagram

```text
default bridge (legacy shared)
user bridge ── DNS names ── isolated subnet
```

## Labs

- `09-01` / `09-02` — filled LTHW references

```bash
./scripts/run-lab.sh 09-01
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

- **PRIMARY:** Docker networking; bridge driver
- See also track [REFERENCES.md](../REFERENCES.md)
