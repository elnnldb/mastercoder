**No live Docker daemon required. No privilege-escalation or escape kits.**

# 08 — Port publish map

## Mental model

hostPort:containerPort[/proto]; validate ranges and proto.

## Diagram

```text
0.0.0.0:8080 → container:80/tcp
```

## Labs

- `08-01` / `08-02` — filled LTHW references

```bash
./scripts/run-lab.sh 08-01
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

- **PRIMARY:** Docker port publishing; networking
- See also track [REFERENCES.md](../REFERENCES.md)
