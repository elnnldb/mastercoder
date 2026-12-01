# 11 — RPC circuit breaker

## Mental model

After consecutive failures, open the circuit; probe half-open after cooldown.

## Diagram

```text
closed --fail×N--> open --cooldown--> half-open --ok--> closed
```

## Labs

- `11-01` / `11-02` — filled LTHW references with failure modes

```bash
./scripts/run-lab.sh 11-01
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

- **PRIMARY:** Circuit breaker / resilience practice
- See also track [REFERENCES.md](../REFERENCES.md)
