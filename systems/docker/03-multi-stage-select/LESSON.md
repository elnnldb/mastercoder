**No live Docker daemon required. No privilege-escalation or escape kits.**

# 03 — Multi-stage final select

## Mental model

Named stages; final image is last stage or `--target` name.

## Diagram

```text
stage builder ──COPY──► stage runtime (final)
                 `--target runtime`
```

## Labs

- `03-01` / `03-02` — filled LTHW references

```bash
./scripts/run-lab.sh 03-01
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

- **PRIMARY:** Dockerfile multi-stage builds
- See also track [REFERENCES.md](../REFERENCES.md)
