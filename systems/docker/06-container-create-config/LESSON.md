**No live Docker daemon required. No privilege-escalation or escape kits.**

# 06 — Container create config

## Mental model

Host IR for Env/Cmd/WorkingDir/User — mirrors create API fields.

## Diagram

```text
ImageConfig + HostConfig overrides → ContainerCreate
```

## Labs

- `06-01` / `06-02` — filled LTHW references

```bash
./scripts/run-lab.sh 06-01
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

- **PRIMARY:** Docker Engine API ContainerCreate; OCI runtime config
- See also track [REFERENCES.md](../REFERENCES.md)
