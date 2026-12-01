# 08 — Metadata auth gate

## Mental model

RPC metadata carries auth tokens; missing/malformed credentials fail closed before dispatch.

## Diagram

```text
metadata authorization: Bearer <token>
deny: missing | empty | non-bearer
```

## Labs

- `08-01` / `08-02` — filled LTHW references with failure modes

```bash
./scripts/run-lab.sh 08-01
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

- **PRIMARY:** gRPC metadata; RFC 6750 Bearer
- See also track [REFERENCES.md](../REFERENCES.md)
