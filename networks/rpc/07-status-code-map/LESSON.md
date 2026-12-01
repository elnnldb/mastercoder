# 07 — Status code map

## Mental model

gRPC status codes in trailers must map to retry/UX policy; OK is zero.

## Diagram

```text
trailers: grpc-status / grpc-message
0=OK … 4=DEADLINE_EXCEEDED … 14=UNAVAILABLE
```

## Labs

- `07-01` / `07-02` — filled LTHW references with failure modes

```bash
./scripts/run-lab.sh 07-01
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

- **PRIMARY:** gRPC status codes
- See also track [REFERENCES.md](../REFERENCES.md)
