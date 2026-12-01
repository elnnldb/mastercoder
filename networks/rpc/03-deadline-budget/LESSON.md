# 03 — Deadline budget

## Mental model

Deadlines are absolute times; child RPCs inherit remaining budget minus local skew.

## Diagram

```text
parent deadline
  └─ child = min(parent, now+local) − skew
```

## Labs

- `03-01` / `03-02` — filled LTHW references with failure modes

```bash
./scripts/run-lab.sh 03-01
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

- **PRIMARY:** gRPC deadline / timeout propagation practice
- See also track [REFERENCES.md](../REFERENCES.md)
