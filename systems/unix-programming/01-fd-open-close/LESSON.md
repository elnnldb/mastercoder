# 01 — open / close / FD allocation

## Mental model

open allocates the lowest free FD; close frees it. Never use FD after close.

## Diagram

```text
open → lowest free FD
close(fd) → FD reusable; OFD closed when last ref drops
```

## Labs

- `01-01` / `01-02` — filled LTHW references (green on host)

```bash
make lab ID=01-01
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

- **PRIMARY:** POSIX.1 open/close
- See also track [REFERENCES.md](../REFERENCES.md)
