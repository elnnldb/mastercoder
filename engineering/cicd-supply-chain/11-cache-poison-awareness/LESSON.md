# 11 — Cache poison awareness

**DEFENSIVE / AUTHORIZED LAB ONLY — host-testable CI/CD & supply-chain policy sketches. No bypass of real signing infrastructure or production admission controllers.**

Cache keys must be scoped (repo/branch/lock) so foreign jobs cannot restore poisoned caches.

## Mental model

cache key scope

## Diagram

```text
  cache key = repo | branch | lock_hash
        │
        ▼
   restore only if same scope + hash
        │ cross-repo
        ▼
      DENY restore
```

## Labs

- `11-01` — Cache key scope (`lab_11_01_cache_key_scope`)
- `11-02` — Scope isolation check (`lab_11_02_cache_scope_isolation`)

```bash
make lab 11-01
```

## Checkpoint

1. Can you teach the lab without scrolling?
2. Did you keep the ethics boundary?

## Standards

- **PRIMARY:** CI cache poisoning awareness (defensive scoping)
- See also track [REFERENCES.md](../REFERENCES.md)
