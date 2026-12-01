# 05 — Overload load shed

## Mental model

Under overload, shed new RPCs fail-closed before queues explode; prefer shedding non-critical methods.

## Diagram

```text
inflight ≥ max → shed
critical methods may reserve headroom
```

## Labs

- `05-01` / `05-02` — filled LTHW references with failure modes

```bash
./scripts/run-lab.sh 05-01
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

- **PRIMARY:** Load shedding / adaptive concurrency practice
- See also track [REFERENCES.md](../REFERENCES.md)
