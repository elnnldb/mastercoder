# 20 — Node Graceful Shutdown

SIGTERM is not optional in containers. Hardcore Node services abort in-flight
accept, stop taking work, then **close** the HTTP server cleanly.

## Mental model

```
process signal → AbortSignal
signal aborted → server.close() → wait for connections to finish
reject new work while draining
```

## Rules

- Prefer `AbortSignal` over ad-hoc boolean flags for cancel trees.
- `server.close()` stops new connections; existing ones must finish or be destroyed on deadline.
- Unit tests inject abort — do not rely on real SIGTERM in vitest.
- Always remove signal listeners in tests to avoid process listener leaks.


## Diagram

```text
SIGINT/SIGTERM ──▶ stop accepting
       │
  drain in-flight ──▶ close servers/DB ──▶ exit
```

## Labs

- `20-01` — Process-signal → AbortSignal façade
- `20-02` — HTTP server close / drain pattern

## Checkpoint

1. What still runs after `server.close()` returns?
2. Why wire AbortSignal instead of a module-level `shuttingDown` bool?

## Standards

**PRIMARY:** [ECMA-262](https://tc39.es/ecma262/) (ECMAScript Language Specification).
Track catalog: [REFERENCES.md](../REFERENCES.md).
