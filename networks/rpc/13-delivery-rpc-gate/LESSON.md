# 13 — Delivery RPC gate

## Mental model

Ship only with deadlines, auth gate, oversize caps, retry policy, and breaker configured.

## Diagram

```text
gates: deadlines ∧ auth ∧ max_msg ∧ retry_policy ∧ breaker
```

## Labs

- `13-01` / `13-02` — filled LTHW references with failure modes

```bash
./scripts/run-lab.sh 13-01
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

- **PRIMARY:** RPC service delivery readiness
- See also track [REFERENCES.md](../REFERENCES.md)
