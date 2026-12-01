# 15 — Delivery Unix gate

## Mental model

Ship when CLOEXEC defaults, umask sane, NOFILE set, and partial-I/O loops exist.

## Diagram

```text
gates: cloexec ∧ umask_sane ∧ nofile ∧ partial_io
```

## Labs

- `15-01` / `15-02` — filled LTHW references (green on host)

```bash
make lab ID=15-01
```

## Common Mistakes

Ignoring short reads/writes; use-after-close; following symlinks unintentionally; assuming advisory locks are mandatory; wall-clock for intervals.

## Checkpoint

1. What invariant does this module enforce?
2. What fails closed under hostile input?
3. How does it connect to the next module?
4. Which POSIX call is load-bearing in production?

## Production depth

Named failure modes, FD/ownership discipline, and assertable gates before ship.

## Standards

- **PRIMARY:** Unix service delivery practice
- See also track [REFERENCES.md](../REFERENCES.md)
