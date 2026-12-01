# 08 — Error envelope API

## Mental model

Host façades model production error policy and failure modes — not language trivia alone.

## Diagram

```text
domain → Problem/RPC error
status 4xx/5xx · no stack in body
id correlate
```

## Labs

- `08-01` / `08-02` — filled LTHW references with failure modes

```bash
./scripts/run-lab.sh 08-01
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

- **PRIMARY:** RFC 7807; JSON-RPC 2.0 errors
- See also track [REFERENCES.md](../REFERENCES.md)
