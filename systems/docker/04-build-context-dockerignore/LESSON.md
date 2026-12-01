**No live Docker daemon required. No privilege-escalation or escape kits.**

# 04 — Build context & dockerignore

## Mental model

Context is the sent tree; dockerignore excludes paths before upload.

## Diagram

```text
context root
  ├─ Dockerfile
  ├─ src/     (sent)
  └─ .git/    (often ignored)
```

## Labs

- `04-01` / `04-02` — filled LTHW references

```bash
./scripts/run-lab.sh 04-01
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

- **PRIMARY:** Docker build context; .dockerignore
- See also track [REFERENCES.md](../REFERENCES.md)
