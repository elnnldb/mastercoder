# 06 — gRPC length-preface frame

## Mental model

gRPC messages on HTTP/2 DATA: 1-byte compressed flag + 4-byte BE length + payload; oversize lengths fail closed.

## Diagram

```text
| C(1) | Length(4 BE) | message… |
reject: n<5 | length > max | n < 5+length
```

## Labs

- `06-01` / `06-02` — filled LTHW references with failure modes

```bash
./scripts/run-lab.sh 06-01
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

- **PRIMARY:** gRPC protocol; HTTP/2 RFC 9113
- See also track [REFERENCES.md](../REFERENCES.md)
