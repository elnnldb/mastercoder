**No live Docker daemon required. No privilege-escalation or escape kits.**

# 12 — Non-root / rootless posture

## Mental model

USER non-root in image; drop dangerous caps; rootless daemon is stronger isolation.

## Diagram

```text
Dockerfile USER 1000  +  CapDrop ALL  +  no --privileged
```

## Labs

- `12-01` / `12-02` — filled LTHW references

```bash
./scripts/run-lab.sh 12-01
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

- **PRIMARY:** Docker security; rootless mode; CIS Docker Benchmark (practice)
- See also track [REFERENCES.md](../REFERENCES.md)
