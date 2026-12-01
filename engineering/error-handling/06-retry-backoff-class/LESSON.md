# 06 — Retry backoff class

## Mental model

Host façades model production error policy and failure modes — not language trivia alone.

## Diagram

```text
classify code → Retryable|Fatal
backoff = min(cap, base·2^n) + jitter
budget gate
```

## Labs

- `06-01` / `06-02` — filled LTHW references with failure modes

```bash
./scripts/run-lab.sh 06-01
```

## Common Mistakes

Stringly errors; unwrap-happy paths; secrets in Display; unbounded retries; missing source chains; swallowing panics across FFI; retrying fatal errno.

## Checkpoint

1. What invariant does this module enforce?
2. What fails closed under hostile/partial input?
3. How does it connect to the next module?
4. Which production incident class does this prevent?

## Production depth

Named failure modes, caps, and assertable gates before ship.

## Standards

- **PRIMARY:** Retry classification; exponential backoff
- See also track [REFERENCES.md](../REFERENCES.md)
