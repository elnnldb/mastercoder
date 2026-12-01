**No live Docker daemon required. No privilege-escalation or escape kits.**

# 00 — Docker engine mindset

## Mental model

Image vs container vs daemon; host labs without a live Docker socket.

## Diagram

```text
client/CLI → daemon API → image store → runtime (runc/containerd)
                    ↑
              host façades here (no /var/run/docker.sock)
```

## Labs

- `00-01` / `00-02` — filled LTHW references

```bash
./scripts/run-lab.sh 00-01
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

- **PRIMARY:** Docker Engine docs; OCI Image/Runtime Spec
- See also track [REFERENCES.md](../REFERENCES.md)
