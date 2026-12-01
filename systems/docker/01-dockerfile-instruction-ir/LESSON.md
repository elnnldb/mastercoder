**No live Docker daemon required. No privilege-escalation or escape kits.**

# 01 — Dockerfile instruction IR

## Mental model

Normalize instruction verbs; order matters for cache and semantics.

## Diagram

```text
FROM → [ARG] → RUN/COPY/ADD → ENV/USER/WORKDIR → CMD|ENTRYPOINT
```

## Labs

- `01-01` / `01-02` — filled LTHW references

```bash
./scripts/run-lab.sh 01-01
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

- **PRIMARY:** Dockerfile reference (Docker Docs)
- See also track [REFERENCES.md](../REFERENCES.md)
