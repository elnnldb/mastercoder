**No live Docker daemon required. No privilege-escalation or escape kits.**

# 11 — Registry auth scope

## Mental model

Pull vs push scopes; deny push without write scope.

## Diagram

```text
token scopes: repository:name:pull[,push]
```

## Labs

- `11-01` / `11-02` — filled LTHW references

```bash
./scripts/run-lab.sh 11-01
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

- **PRIMARY:** Docker Registry HTTP API V2; token auth
- See also track [REFERENCES.md](../REFERENCES.md)
