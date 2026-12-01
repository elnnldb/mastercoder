# 08 — dup2 redirection

## Mental model

dup2(old, new) makes new refer to the same OFD as old — classic stdin/out redirect.

## Diagram

```text
open("log") → fd
dup2(fd, 1) → stdout → log
close(fd)
```

## Labs

- `08-01` / `08-02` — filled LTHW references (green on host)

```bash
make lab ID=08-01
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

- **PRIMARY:** POSIX.1 dup/dup2
- See also track [REFERENCES.md](../REFERENCES.md)
