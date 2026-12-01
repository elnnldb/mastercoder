# 01 — JSON-RPC 2.0 envelope

## Mental model

JSON-RPC 2.0 messages are objects with jsonrpc=2.0, method/params or result/error, and id for correlation.

## Diagram

```text
request {jsonrpc, method, params, id}
response {jsonrpc, result|error, id}
notification: request without id
```

## Labs

- `01-01` / `01-02` — filled LTHW references with failure modes

```bash
./scripts/run-lab.sh 01-01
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

- **PRIMARY:** JSON-RPC 2.0 specification
- See also track [REFERENCES.md](../REFERENCES.md)
