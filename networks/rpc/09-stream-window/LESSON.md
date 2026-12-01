# 09 — Stream window / backpressure

## Mental model

Streaming RPCs track outstanding messages; send only while window > 0.

## Diagram

```text
window -= 1 on send
window += n on credit
block/shed when window == 0
```

## Labs

- `09-01` / `09-02` — filled LTHW references with failure modes

```bash
./scripts/run-lab.sh 09-01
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

- **PRIMARY:** HTTP/2 flow control concepts; gRPC streaming practice
- See also track [REFERENCES.md](../REFERENCES.md)
