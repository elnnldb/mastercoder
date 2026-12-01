**No live Docker daemon required. No privilege-escalation or escape kits.**

# 10 — Compose service dependencies

## Mental model

depends_on orders start; healthy gate waits on healthcheck.

## Diagram

```text
db (healthy) ──depends_on──► api ──► worker
```

## Labs

- `10-01` / `10-02` — filled LTHW references

```bash
./scripts/run-lab.sh 10-01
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

- **PRIMARY:** Compose specification
- See also track [REFERENCES.md](../REFERENCES.md)
