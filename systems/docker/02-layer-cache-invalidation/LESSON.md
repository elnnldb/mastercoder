**No live Docker daemon required. No privilege-escalation or escape kits.**

# 02 — Layer cache invalidation

## Mental model

A layer cache key is parent digest + instruction text; change either → miss.

## Diagram

```text
parent_digest ⊕ instruction_text → cache_key
  miss ⇒ rebuild this layer and all children
```

## Labs

- `02-01` / `02-02` — filled LTHW references

```bash
./scripts/run-lab.sh 02-01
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

- **PRIMARY:** BuildKit cache; Docker layer caching docs
- See also track [REFERENCES.md](../REFERENCES.md)
