# 04 — Idempotent retry

## Mental model

Retries are safe only for idempotent methods or with idempotency keys; honor budget and attempt caps.

## Diagram

```text
attempt ≤ max ∧ !expired ∧ (idempotent ∨ key)
  → backoff then retry
```

## Labs

- `04-01` / `04-02` — filled LTHW references with failure modes

```bash
./scripts/run-lab.sh 04-01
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

- **PRIMARY:** API idempotency practice; gRPC retry policy concepts
- See also track [REFERENCES.md](../REFERENCES.md)
