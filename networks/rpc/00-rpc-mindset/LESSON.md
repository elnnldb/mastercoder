# 00 — RPC mindset

## Mental model

RPC hides the network behind a procedure call. Hardcore work owns framing, correlation, deadlines, and failure classes — not happy-path stubs.

## Diagram

```text
client stub → encode → transport → decode → handler
         ←  corr-id / deadline / status  ←
```

## Labs

- `00-01` / `00-02` — filled LTHW references with failure modes

```bash
./scripts/run-lab.sh 00-01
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

- **PRIMARY:** JSON-RPC 2.0; gRPC over HTTP/2 (RFC 9113)
- See also track [REFERENCES.md](../REFERENCES.md)
