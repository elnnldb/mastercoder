# 09 — fcntl flags

## Mental model

F_GETFL/F_SETFL for O_NONBLOCK; F_GETFD/F_SETFD for FD_CLOEXEC.

## Diagram

```text
OFD flags (O_NONBLOCK) vs FD flags (FD_CLOEXEC)
  CLOEXEC → close-on-exec
```

## Labs

- `09-01` / `09-02` — filled LTHW references (green on host)

```bash
make lab ID=09-01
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

- **PRIMARY:** POSIX.1 fcntl
- See also track [REFERENCES.md](../REFERENCES.md)
