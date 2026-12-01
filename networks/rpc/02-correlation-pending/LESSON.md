# 02 — Correlation & pending map

## Mental model

Each in-flight RPC needs a correlation id; responses without a pending entry are dropped or logged.

## Diagram

```text
send(id) → pending.insert(id, deadline)
recv(id) → pending.remove(id) | orphan
```

## Labs

- `02-01` / `02-02` — filled LTHW references with failure modes

```bash
./scripts/run-lab.sh 02-01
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

- **PRIMARY:** JSON-RPC id; gRPC stream id / HTTP/2 practice
- See also track [REFERENCES.md](../REFERENCES.md)
