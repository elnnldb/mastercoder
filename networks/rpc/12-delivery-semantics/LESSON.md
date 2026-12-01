# 12 — At-most / at-least once

## Mental model

RPC delivery is usually at-most-once unless the app adds idempotency for at-least-once retries.

## Diagram

```text
transport: at-most-once
with idem key + retry: at-least-once effect
exactly-once: outbox/dedupe (app)
```

## Labs

- `12-01` / `12-02` — filled LTHW references with failure modes

```bash
./scripts/run-lab.sh 12-01
```

## Common Mistakes

Happy-path stubs; retrying non-idempotent calls; ignoring deadlines; unbounded message lengths; missing grpc-status trailers; auth after side effects.

## Checkpoint

1. What invariant does this module enforce?
2. What fails closed under hostile/partial input?
3. How does it connect to the next module?
4. Which production incident class does this prevent?

## Production depth

Named failure modes, caps, correlation, and assertable gates before ship.

## Standards

- **PRIMARY:** Enterprise integration patterns; RPC retry semantics
- See also track [REFERENCES.md](../REFERENCES.md)
